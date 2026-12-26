use rquickjs::{Ctx, Result, function::Func};

use crate::engine::quickjs::js_error;

pub(super) fn install(ctx: &Ctx<'_>) -> Result<()> {
    ctx.globals().set("fetch", Func::from(fetch))
}

fn fetch(ctx: Ctx<'_>) -> Result<()> {
    Err(js_error::type_error(
        &ctx,
        "fetch isn't available to scripts in the browser",
    ))
}
