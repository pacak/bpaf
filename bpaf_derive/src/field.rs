use syn::{PathArguments, Type};

#[derive(Debug, Copy, Clone)]
pub(crate) enum Shape {
    Optional,
    Multiple,
    Bool,
    Unit,
    Plain,
}

impl Shape {
    pub(crate) fn make(ty: &Type) -> Self {
        fn has_one_type_arg(args: &PathArguments) -> bool {
            matches!(
                args,
                PathArguments::AngleBracketed(arg) if arg.args.len() == 1
                    && matches!(arg.args.first(), Some(syn::GenericArgument::Type(_)))
            )
        }

        fn try_make(ty: &Type) -> Option<Shape> {
            if let Type::Tuple(syn::TypeTuple { elems, .. }) = ty
                && elems.is_empty()
            {
                return Some(Shape::Unit);
            }

            let last = match ty {
                Type::Path(p) => p.path.segments.last()?,
                _ => return None,
            };
            if last.ident == "Vec" {
                has_one_type_arg(&last.arguments).then_some(Shape::Multiple)
            } else if last.ident == "Option" {
                has_one_type_arg(&last.arguments).then_some(Shape::Optional)
            } else if last.ident == "bool" {
                Some(Shape::Bool)
            } else {
                None
            }
        }

        try_make(ty).unwrap_or(Shape::Plain)
    }
}
