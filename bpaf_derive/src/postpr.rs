//! Type-changing postprocessing annotations accumulated on top of a parser

use proc_macro2::{Group, Ident, TokenStream, TokenTree};
use quote::quote;
use syn::parse::ParseStream;

use crate::{
    attr::lookup_op,
    decls::{POSTPR_DECL, Post, REPETITION_DECL, RepetitionKind},
};

/// Replace `_` placeholders in a type with `replacement`
fn substitute_infer(tokens: TokenStream, replacement: &TokenStream) -> TokenStream {
    let mut res = TokenStream::new();
    for tt in tokens {
        match tt {
            TokenTree::Ident(ref ident) if ident == "_" => res.extend(replacement.clone()),
            TokenTree::Group(group) => {
                let mut new = Group::new(
                    group.delimiter(),
                    substitute_infer(group.stream(), replacement),
                );
                new.set_span(group.span());
                res.extend(std::iter::once(TokenTree::Group(new)));
            }
            other => res.extend(std::iter::once(other)),
        }
    }
    res
}

fn untyped_postpr_error(ts: &TokenStream) -> syn::Error {
    let msg = "All transforming operations must specify the output type \
                       with turbo fish, try adding `::<Type>` before parens";
    syn::Error::new_spanned(ts, msg)
}

/// Accumulates type-changing postprocessing annotations together with the
/// output type they produce.
pub(crate) struct Postpr {
    /// Chained methods (`.map(f)`, `.fallback(1)`, …) in annotation order
    body: TokenStream,
    /// Current output type
    oty: TokenStream,
    /// First type changing operation without an explicit type; when set the
    /// parser can only be rendered as an expression
    untyped: Option<TokenStream>,
}

impl Postpr {
    pub(crate) fn new(ty: &Ident) -> Self {
        Self {
            body: TokenStream::new(),
            oty: quote!(#ty),
            untyped: None,
        }
    }

    /// Consume a postprocessing annotation, `false` if the input doesn't start
    /// with one. An untyped type change is recorded and reported by
    /// [`Self::oty`].
    pub(crate) fn lookup(&mut self, input: ParseStream) -> syn::Result<bool> {
        if let Some(rep) = lookup_op(REPETITION_DECL, input)? {
            self.body.extend(rep.tokens.clone());
            let current = self.oty.clone();
            let oty = &self.oty;
            match rep.kind {
                RepetitionKind::Optional => self.oty = quote!(Option<#oty>),
                RepetitionKind::Many | RepetitionKind::Some => self.oty = quote!(Vec<#oty>),
                RepetitionKind::Count => self.oty = quote!(usize),
                RepetitionKind::Last => {}
                RepetitionKind::Collect => {
                    if let Some(ty) = rep.ty {
                        let ty = quote!(#ty);
                        self.oty = substitute_infer(ty, &current);
                    } else {
                        self.untyped.get_or_insert(rep.tokens);
                    }
                }
            }
            return Ok(true);
        }
        let Some(post) = lookup_op(POSTPR_DECL, input)? else {
            return Ok(false);
        };
        match post {
            Post::KeepType(ts) => self.body.extend(ts),
            Post::ChangeTypeKnown { ts, ty } => {
                self.body.extend(ts);
                self.oty = quote!(#ty);
            }
            Post::ChangeTypeUnknown(ts) => {
                self.body.extend(ts.clone());
                self.untyped.get_or_insert(ts);
            }
        }
        Ok(true)
    }

    /// Chained postprocessing methods
    pub(crate) fn body(&self) -> &TokenStream {
        &self.body
    }

    /// Output type after postprocessing, errors out when a type changing
    /// operation didn't specify it with a turbofish
    pub(crate) fn oty(&self) -> syn::Result<&TokenStream> {
        if let Some(ts) = &self.untyped {
            return Err(untyped_postpr_error(ts));
        }
        Ok(&self.oty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proc_macro2::Span;
    use syn::parse::Parser;

    fn postpr(ty: &str, tokens: TokenStream) -> syn::Result<Postpr> {
        let mut post = Postpr::new(&Ident::new(ty, Span::call_site()));
        (|input: ParseStream| {
            while post.lookup(input)? {}
            Ok(TokenStream::new())
        })
        .parse2(tokens)?;
        Ok(post)
    }

    #[test]
    fn untyped_type_change_errors_on_oty() {
        let post = postpr("Foo", quote!(map(f))).unwrap();
        assert!(post.oty().is_err());
        assert_eq!(post.body().to_string(), ". map (f)");
    }

    #[test]
    fn typed_type_change_updates_oty() {
        let post = postpr("Foo", quote!(map::<bool>(f))).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "bool");
    }

    #[test]
    fn keep_type_leaves_oty_alone() {
        let post = postpr("Foo", quote!(fallback(1))).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Foo");
    }

    #[test]
    fn optional_wraps_output_type() {
        let post = postpr("Foo", quote!(optional)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Option < Foo >");
        assert_eq!(post.body().to_string(), ". optional ()");
    }

    #[test]
    fn optional_before_map_uses_map_type() {
        let post = postpr("Foo", quote!(optional, map::<()>(f))).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "()");
        assert_eq!(
            post.body().to_string(),
            ". optional () . map :: < _ , () > (f)"
        );
    }

    #[test]
    fn optional_after_map_wraps_map_type() {
        let post = postpr("Foo", quote!(map::<()>(f), optional)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Option < () >");
        assert_eq!(
            post.body().to_string(),
            ". map :: < _ , () > (f) . optional ()"
        );
    }

    #[test]
    fn other_repetitions_update_output_type() {
        let post = postpr("Foo", quote!(many)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Vec < Foo >");

        let post = postpr("Foo", quote!(some("msg"))).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Vec < Foo >");

        let post = postpr("Foo", quote!(count)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "usize");

        let post = postpr("Foo", quote!(last)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Foo");
    }

    #[test]
    fn collect_with_full_type() {
        let post = postpr("Foo", quote!(collect::<Vec<Bar>>)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Vec < Bar >");
        assert_eq!(post.body().to_string(), ". collect :: < Vec < Bar > > ()");
    }

    #[test]
    fn collect_with_inferred_type() {
        let post = postpr("Foo", quote!(collect::<Vec<_>>)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Vec < Foo >");
        assert_eq!(post.body().to_string(), ". collect :: < Vec < _ > > ()");

        let post = postpr("Foo", quote!(optional, collect::<Vec<_>>)).unwrap();
        assert_eq!(post.oty().unwrap().to_string(), "Vec < Option < Foo > >");
    }

    #[test]
    fn bare_collect_leaves_output_type_unresolved() {
        let post = postpr("Foo", quote!(collect)).unwrap();
        assert!(post.oty().is_err());
    }
}
