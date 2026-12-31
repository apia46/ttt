use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Attribute, DeriveInput, Expr, ExprLit, Lit, parse::Parse};

mod make_layout;

#[proc_macro]
pub fn parse_color(input:TokenStream) -> TokenStream {
    let Expr::Lit(ExprLit { lit: Lit::Str(string), .. }) = syn::parse_macro_input!(input as Expr) else {
        return quote!(compile_error!("Macro input should be a string literal")).into();
    };
    match color::parse_color(&string.value()) {
        Ok(color) => {
            let [r, g, b, a] = color.to_alpha_color::<color::Srgb>().components;
            quote!(vello::peniko::Color::new([#r, #g, #b, #a])).into()
        },
        Err(err) => {
            let err = format!("{err:?}");
            quote!(compile_error!(#err)).into()
        }
    }
}

#[proc_macro]
pub fn make_layout(input:TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as make_layout::Input);
    quote! { #input }.into()
}

#[proc_macro_derive(HasContext)]
pub fn has_context(input:TokenStream) -> TokenStream {
    let ast = syn::parse_macro_input!(input as syn::DeriveInput);
    let name = &ast.ident;
    quote::quote! {
        impl<T:crate::space::Context> crate::ui::HasContext for #name<T> {
            type Ctx = T;
        }
    }.into()
}

#[proc_macro_derive(Draw)]
pub fn draw(input:TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as SimpleEnum);
    let draw = input.make_match(
        quote!(crate::ui::Draw::draw(inner, renderer, state)),
        quote!({})
    );
    let get_rect = input.make_match(
        quote!(crate::ui::Draw::get_rect(inner, renderer)),
        quote!(None),
    );
    let name = input.name;
    quote::quote! {
        impl<T:crate::space::Context> crate::ui::Draw for #name<T> {
            fn draw(&mut self, renderer:&mut crate::render::Renderer, state:T::State<'_>) {
                #draw
            }

            fn get_rect(&mut self, renderer:&mut crate::render::Renderer) -> Option<crate::space::Contexted<vello::kurbo::Rect, T>> {
                #get_rect
            }
        }
    }.into()
}

#[proc_macro_derive(Interact, attributes(no_interact))]
pub fn interact(input:TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as SimpleEnum);
    let mouse_moved = input.make_match_with_pred(
        quote!(crate::ui::Interact::mouse_moved(inner, input_state, state)),
        quote!({}),
        |attrs| attrs.iter().all(|a| !a.path().is_ident("no_interact"))
    );
    let name = input.name;
    quote::quote! {
        impl<T:crate::space::Context> crate::ui::Interact for #name<T> {
            fn mouse_moved(&mut self, input_state:&crate::input::InputState, state:T::State<'_>) {
                #mouse_moved
            }
        }
    }.into()
}


struct SimpleEnum {
    name: syn::Ident,
    variants: Vec<SimpleVariant>,
}

struct SimpleVariant {
    name: syn::Ident,
    has_inner: bool,
    attrs: Vec<Attribute>,
}

impl Parse for SimpleEnum {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let data:DeriveInput = input.parse()?;
        let name = data.ident;
        let syn::Data::Enum(data) = data.data else {
            return Err(input.error("Expected enum"))
        };

        let variants = data.variants.into_iter().map(|v| {
            let syn::Variant { ident, fields, attrs, .. } = v;
            let has_inner = match fields {
                syn::Fields::Unnamed(syn::FieldsUnnamed { unnamed, .. }) => {
                    if unnamed.len() > 1 { return Err("Expected at most 1 field") }
                    true
                },
                syn::Fields::Unit => false,
                syn::Fields::Named(_) => return Err("Expected unit or 1 unnamed field"),
            };
            Ok(SimpleVariant {
                name: ident, has_inner, attrs
            })
        }).collect::<Result<Vec<_>, _>>().map_err(|s| input.error(s))?;

        Ok(SimpleEnum { name, variants })
    }
}

impl SimpleEnum {
    fn make_match(&self, some:TokenStream2, none:TokenStream2) -> TokenStream2 {
        self.make_match_with_pred(some, none, |_| true)
    }

    // input the part after the =>; input is named `inner` in the some case
    fn make_match_with_pred(&self, some:TokenStream2, none:TokenStream2, pred:fn(&[Attribute])->bool) -> TokenStream2 {
        let name = &self.name;
        let branches = self.variants.iter().map(|variant| {
            let var_name = &variant.name;
            if variant.has_inner && (pred)(&variant.attrs) {
                quote! { #name::#var_name(inner) => #some }
            } else {
                quote! { #name::#var_name => #none }
            }
        });
        quote::quote! {
            match self {
                #(#branches),*
            }
        }
    }
}

