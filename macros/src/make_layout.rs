use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Error, Expr, Ident, LitFloat, Token, Type, braced, parenthesized, parse::{Parse, ParseStream}, punctuated::Punctuated};

pub struct Input {
    context: Context,
    items: Option<Expr>,
    position: Option<Expr>,
    container: Container,
}

struct Context {
    items_type: Type,
}

struct State {
    interacts: Vec<TokenStream>,
}

impl Parse for Input {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        let items = if lookahead.peek(Ident) {
            Some(input.parse()?)
        } else if lookahead.peek(Token![_]) {
            let _:Token![_] = input.parse()?;
            None
        } else {
            return Err(lookahead.error())
        };
        let _:Token![:] = input.parse()?;
        let items_type = input.parse()?;
        let _:Token![,] = input.parse()?;
        let lookahead = input.lookahead1();
        let position = if lookahead.peek(Ident) {
            Some(input.parse()?)
        } else if lookahead.peek(Token![_]) {
            let _:Token![_] = input.parse()?;
            None
        } else {
            return Err(lookahead.error())
        };
        let _:Token![,] = input.parse()?;
        let container = input.parse()?;
        Ok(Input {
            context: Context { items_type },
            items, position, container
        })
    }
}

impl ToTokens for Input {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Input { context, items, position, container } = self;
        let Context { items_type } = &self.context;
        let mut state = State { interacts: vec![] };
        let container = container.to_tokens(context, &mut state);
        let State { interacts } = state;
        let items = match items {
            Some(items) => quote! { #items },
            None => quote! { <#items_type>::default() },
        };
        let position = match position {
            Some(position) => quote! { #position },
            None => quote! { crate::space::Space::wrapped(vello::kurbo::Point::ZERO) }
        };
        tokens.extend(quote! {
            crate::ui::layout::Layout::new(
                #items, #position, #container, vec![#(#interacts),*]
            )
        });
    }
}

enum LayoutPart {
    Item(Item),
    Special(Special),
}

impl Parse for LayoutPart {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        if lookahead.peek(Token![$]) {
            let _:Token![$] = input.parse()?;
            Ok(LayoutPart::Special(input.parse()?))
        } else if lookahead.peek(Ident) {
            Ok(LayoutPart::Item(input.parse()?))
        } else {
            Err(lookahead.error())
        }
    }
}

impl LayoutPart {
    fn to_tokens(&self, context:&Context, state:&mut State) -> TokenStream {
        match self {
            LayoutPart::Item(item) => {
                let item = item.to_tokens(context, state);
                quote! { crate::ui::layout::LayoutPart::Item(#item) }
            },
            LayoutPart::Special(Special::Container(container)) => {
                let container = container.to_tokens(context, state);
                quote! { crate::ui::layout::LayoutPart::Container(#container) }
            },
            LayoutPart::Special(Special::Space(space)) => {
                quote! { crate::ui::layout::LayoutPart::Space(#space) }
            }
        }
    }
}

enum Special {
    Container(Container),
    Space(LitFloat),
}

impl Parse for Special {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let variant:Ident = input.parse()?;
        match variant.to_string().as_str() {
            "cont" => {
                let _:Token![::] = input.parse()?;
                Ok(Special::Container(input.parse()?))
            },
            "space" => {
                let space;
                parenthesized!(space in input);
                let space = space.parse()?;
                Ok(Special::Space(space))
            },
            _ => Err(input.error("expected "))
        }
    }
}

struct Container {
    flow: ContainerFlow,
    spacing: Expr,
    contents: Punctuated<LayoutPart, Token![,]>,
    minimum_size: Option<Expr>,
}

enum ContainerFlow { Vertical, Horizontal }

impl ToTokens for ContainerFlow {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            ContainerFlow::Vertical => tokens.extend(quote! {crate::ui::FlowDirection::Vertical}),
            ContainerFlow::Horizontal => tokens.extend(quote! {crate::ui::FlowDirection::Horizontal}),
        }
    }
}

impl Parse for Container {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let flow:Ident = input.parse()?;
        let flow = match flow.to_string().as_str() {
            "vert" => ContainerFlow::Vertical,
            "horiz" => ContainerFlow::Horizontal,
            _ => return Err(input.error("expected container flow (`vert` or `horiz`)")),
        };
        let paren;
        parenthesized!(paren in input);
        let spacing = paren.parse()?;
        let minimum_size = if paren.peek(Token![,]) {
            let _:Token![,] = paren.parse()?;
            let name:Ident = paren.parse()?;
            if name != "min" { return Err(input.error("expected `min`")) }
            let _:Token![:] = paren.parse()?;
            Some(paren.parse()?)
        } else { None };
        let contents;
        braced!(contents in input);
        let contents = contents.parse_terminated(LayoutPart::parse, Token![,])?;
        Ok(Container { flow, spacing, contents, minimum_size })
    }
}

impl Container {
    fn to_tokens(&self, context:&Context, state:&mut State) -> TokenStream {
        let Container { flow, spacing, contents, minimum_size } = self;
        let contents:Punctuated<TokenStream, Token![,]> = contents.iter().map(|p| p.to_tokens(context, state)).collect();
        let minimum_size = if let Some(size) = minimum_size { quote!(#size) } else {
            quote! { crate::space::Space::wrapped(Default::default()) }
        };
        quote! {
            crate::ui::layout::Container::new(#flow, #spacing, vec![#contents], #minimum_size)
        }
    }
}

struct Item {
    path: Punctuated<Ident, Token![.]>,
    is_interact: bool,
}

impl Parse for Item {
    fn parse(input:ParseStream) -> syn::Result<Self> {
        let path = Punctuated::parse_separated_nonempty(input)?;
        let is_interact = if input.peek(Token![+]) {
            let _:Token![+] = input.parse()?;
            let modifiers:Ident = input.parse()?;
            if modifiers == "i" { true } else {
                return Err(Error::new(modifiers.span(), "expected `i`"));
            }
        } else { false };
        Ok(Item { path, is_interact })
    }
}

impl Item {
    fn to_tokens(&self, context:&Context, state:&mut State) -> TokenStream {
        let Context { items_type, .. } = context;
        let path = self.path.iter();
        let path = quote! { #(.#path)* };
        if self.is_interact {
            state.interacts.push(quote! {
                Box::from(crate::ui::layout::infer(|h:&mut #items_type| &mut h #path)) as _
            })
        }
        quote! { |h: &mut #items_type| &mut h #path }
    }
}

