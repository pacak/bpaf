use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Attribute, Error, Ident, braced, parenthesized, parse::ParseStream, token};

use crate::{
    attr::{lookup_decl, lookup_op, parse_attr},
    decls::{CMD, EXTERNAL_DECL, FLAG_MOD, Generate, LITERAL, NEST, SKIP},
    fields,
    help::Help,
    outer::{Trigger, parse_command, parse_construct, parse_nested},
    postpr::Postpr,
    split_attrs,
    utils::snake_case_ident,
};

/// handles whole of struct or enum, delegating fields to separate parsers
pub(crate) fn parse_inner(input: ParseStream) -> syn::Result<(Ident, TokenStream)> {
    let lookahead = input.lookahead1();
    let content;
    if lookahead.peek(token::Struct) {
        input.parse::<token::Struct>()?;
        let ty = input.parse::<Ident>()?;
        let name = quote!(#ty);
        let inner = input.lookahead1();
        if inner.peek(token::Brace) {
            // `struct Foo { field: ty, ..}`
            braced!(content in input);
            if content.is_empty() {
                Ok((ty, quote!(::bpaf::pure(#name {}))))
            } else {
                Ok((ty, struct_or_variant(true, name, &content)?))
            }
        } else if inner.peek(token::Paren) {
            // `struct Foo (ty, ..);`
            parenthesized!(content in input);
            input.parse::<token::Semi>()?;
            if content.is_empty() {
                Ok((ty, quote!(::bpaf::pure(#name()))))
            } else {
                Ok((ty, struct_or_variant(false, name, &content)?))
            }
        } else if inner.peek(token::Semi) {
            // `struct Foo;`
            input.parse::<token::Semi>()?;
            Ok((ty, quote!(::bpaf::pure(#name))))
        } else {
            Err(inner.error())
        }
    } else if lookahead.peek(token::Enum) {
        input.parse::<token::Enum>()?;
        let ty = input.parse::<Ident>()?;
        braced!(content in input);
        let mut branches = Vec::new();
        while !content.is_empty() {
            let (help, bpaf) = split_attrs(content.call(Attribute::parse_outer)?)?;
            parse_attr(bpaf, |input| {
                let skipped = lookup_decl(&SKIP, input)?.is_some();
                let body = parse_variant(help, input, &ty, &content)?;
                if !skipped {
                    branches.push(body);
                }
                Ok(())
            })?;
        }
        if branches.is_empty() {
            Err(Error::new_spanned(ty, "enum with no branches?"))
        } else if branches.len() == 1 {
            Ok((ty, branches.remove(0)))
        } else {
            let span = Span::call_site();
            let mut decls = TokenStream::new(); // declare variant
            let mut args = TokenStream::new(); // combine variants together
            for (ix, var) in branches.iter().enumerate() {
                let name = Ident::new(&format!("alt{ix}"), span);
                decls.extend(quote::quote!(let #name = #var; ));
                args.extend(quote::quote!(#name,));
            }
            Ok((ty, quote::quote! {{ #decls ::bpaf::construct!([ #args ])}}))
        }
    } else {
        Err(lookahead.error())
    }
}

/// handles a non empty collection of named or unnamed fields
fn struct_or_variant(
    named: bool,
    name: TokenStream,
    input: ParseStream,
) -> syn::Result<TokenStream> {
    let mut decls = TokenStream::new();
    let mut args = TokenStream::new();
    let mut cnt = 0;
    while !input.is_empty() {
        let (name, body) = if named {
            fields::parse_named(input)?
        } else {
            let name = Ident::new(&format!("f{cnt}"), Span::call_site());
            (name, fields::parse_unnamed(input)?)
        };
        cnt += 1;
        decls.extend(quote::quote! { let #name = #body; });
        args.extend(quote::quote! { #name, });
    }
    let args = if named {
        quote!({ #args })
    } else {
        quote!(( #args ))
    };
    Ok(quote! {{
        #decls
        ::bpaf::construct!(#name #args)
    }})
}

/// Parser payload of an enum variant before a variant-level consumer applies
enum VariantPayload {
    /// `Enum::Variant`, `Enum::Variant {}` or `Enum::Variant()`: the fallback
    /// is a required flag
    Unit(TokenStream),
    /// Parser built from the variant fields, the fallback is `construct!(..)`
    Fields(TokenStream),
}

impl VariantPayload {
    /// Parser to feed into a variant-level `command`/`nest`/`literal`
    fn into_parser(self) -> TokenStream {
        match self {
            VariantPayload::Unit(tag) => quote!(::bpaf::pure(#tag)),
            VariantPayload::Fields(body) => body,
        }
    }
}

/// Parse one enum variant together with its `#[bpaf(...)]` and doc attributes
/// and emit its token stream right away. Returns `None` for skipped variants.
fn parse_variant(
    doc: Vec<String>,
    bpaf: ParseStream,
    enum_name: &Ident,
    input: ParseStream,
) -> syn::Result<TokenStream> {
    let ident = input.parse::<Ident>()?;
    let name = quote::quote!(#enum_name::#ident);
    let content;
    let (body, unit) = if input.peek(token::Brace) {
        braced!(content in input);
        if content.is_empty() {
            (TokenStream::new(), Some(quote!(#name {})))
        } else {
            (struct_or_variant(true, name, &content)?, None)
        }
    } else if input.peek(token::Paren) {
        parenthesized!(content in input);
        // TODO: here I can check if content is a single variant
        //       with no annotations, so those two invovations are equivalent
        //
        // #[bpaf(short('x'))
        // Foo(String)
        //
        // Foo(
        //     #[bpaf(short('x'))]
        //     String
        // )
        if content.is_empty() {
            (TokenStream::new(), Some(quote!(#name())))
        } else {
            (struct_or_variant(false, name, &content)?, None)
        }
    } else if input.peek(token::Comma) || input.is_empty() {
        (TokenStream::new(), Some(name))
    } else {
        return Err(input.error("Unexpected token"));
    };

    // trailing comma or variant separator
    input.parse::<Option<token::Comma>>()?;

    let payload = if let Some(unit) = unit {
        VariantPayload::Unit(unit)
    } else if bpaf.is_empty() {
        return Ok(body);
    } else {
        VariantPayload::Fields(body)
    };

    let genr = Generate {
        vis: None,
        name: ident.clone(),
    };
    if let Some(ext) = lookup_op(EXTERNAL_DECL, bpaf)? {
        let fname = snake_case_ident(&ident);
        Ok(ext.unwrap_or_else(|| quote!(#fname())))
    } else if let Some(cmd) = lookup_decl(&CMD, bpaf)? {
        let inner = payload.into_parser();
        Ok(parse_command(doc, genr, cmd, &ident, inner, bpaf)?.expr())
    } else if lookup_decl(&NEST, bpaf)?.is_some() {
        let inner = payload.into_parser();
        Ok(parse_nested(doc, genr, &ident, Trigger::Named, inner, bpaf)?.expr())
    } else if let Some(lit) = lookup_decl(&LITERAL, bpaf)? {
        let inner = payload.into_parser();
        let trigger = Trigger::Literal(lit);
        Ok(parse_nested(doc, genr, &ident, trigger, inner, bpaf)?.expr())
    } else {
        match payload {
            // nothing, `short`/`long`/`env`: a required flag
            VariantPayload::Unit(tag) => {
                let mut body = TokenStream::new();
                let names = fields::parse_names(&mut body, Some(&ident), bpaf)?;
                fields::default_name(&mut body, names.has_name, Some(&ident), bpaf.span())?;
                body.extend(quote!(.req_flag(#tag)));
                let mut tail = TokenStream::new();
                while let Some(ts) = lookup_op(FLAG_MOD, bpaf)? {
                    tail.extend(ts);
                }
                let mut help = Help::help(doc);
                let mut post = Postpr::new(enum_name);
                while post.lookup(bpaf)? || help.lookup(bpaf)? {}
                let postpr = post.body();
                Ok(quote!(#body #help #tail #postpr))
            }
            VariantPayload::Fields(body) => {
                Ok(parse_construct(doc, genr, enum_name.clone(), body, bpaf)?.expr())
            }
        }
    }
}
