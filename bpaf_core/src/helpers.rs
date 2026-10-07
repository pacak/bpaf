use crate::{Ctx, Error, Parser, Visitor, macros::example_cd};

/// Parser wrapper that strips a leading cargo subcommand name
///
/// Created with [`cargo_helper`]
///
#[doc = example_cd!("cargo_helper")]
pub struct Cargo<P> {
    name: &'static str,
    inner: P,
}

/// Strip the cargo subcommand name from the argument list
///
/// Cargo passes the subcommand name as the first argument when it runs a
/// plugin: `cargo pretty` spawns `cargo-pretty pretty ...`. This wrapper
/// removes the leading `name` when it matches, so the parser sees the same
/// arguments in both invocations.
///
#[doc = example_cd!("cargo_helper")]
pub fn cargo_helper<P>(name: &'static str, inner: P) -> Cargo<P> {
    Cargo { name, inner }
}

impl<P: Parser> Parser for Cargo<P> {
    type Output = P::Output;

    fn eval<'p>(&'p self, ctx: Ctx<'p>) -> impl Future<Output = Result<Self::Output, Error>> {
        if ctx.shared.args.get(0).is_some_and(|v| v == self.name) {
            ctx.cursor().update(|c| if c == 0 { 1 } else { c });
        }
        self.inner.eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.inner.visit(visitor)
    }
}
