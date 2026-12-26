use proc_macro::TokenStream;
use quote::quote;
use syn::{Expr, ExprLit, Lit};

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

