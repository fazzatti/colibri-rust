//! Inspect Rust expressions embedded in the JSON and Tokio macro grammars
//! used by this SDK. A new grammar must be reviewed before the gate passes.
use super::*;
use syn::{Ident, braced, bracketed, token};

pub struct Json(pub Vec<Expr>);

fn json_values(input: ParseStream<'_>, object: bool, items: &mut Vec<Expr>) -> syn::Result<()> {
    while !input.is_empty() {
        if object {
            items.push(input.parse()?);
            input.parse::<Token![:]>()?;
        }
        let inner: Json = input.parse()?;
        items.extend(inner.0);
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
    }
    Ok(())
}
impl Parse for Json {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut items = Vec::new();
        if input.peek(token::Brace) {
            let content;
            braced!(content in input);
            json_values(&content, true, &mut items)?;
        } else if input.peek(token::Bracket) {
            let content;
            bracketed!(content in input);
            json_values(&content, false, &mut items)?;
        } else {
            items.push(input.parse()?);
        }
        Ok(Self(items))
    }
}

fn bias(input: ParseStream<'_>) -> syn::Result<()> {
    if input.peek(Ident) && input.peek2(Token![;]) {
        let id: Ident = input.parse()?;
        if id != "biased" {
            return Err(input.error("unknown scheduling directive"));
        }
        input.parse::<Token![;]>()?;
    }
    Ok(())
}
pub struct Join(pub Punctuated<Expr, Token![,]>);
impl Parse for Join {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        bias(input)?;
        Ok(Self(Punctuated::<Expr, Token![,]>::parse_terminated(
            input,
        )?))
    }
}
pub struct Select(pub Vec<(Expr, Expr)>);
impl Parse for Select {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        bias(input)?;
        let mut actions = Vec::new();
        while !input.is_empty() {
            Pat::parse_multi_with_leading_vert(input)?;
            input.parse::<Token![=]>()?;
            let future = input.parse()?;
            input.parse::<Token![=>]>()?;
            let action = input.parse()?;
            actions.push((future, action));
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(Self(actions))
    }
}
