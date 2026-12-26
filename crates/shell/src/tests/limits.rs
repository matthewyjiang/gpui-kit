//! What happens to a script that passes a limit its host set.

use std::{cell::RefCell, ops::Deref, rc::Rc, time::Duration};

use gpui::{Empty, Entity, IntoElement as _, TestAppContext, VisualTestContext};

use crate::{LimitReached, RuntimeLimits, ScriptView, ShellRuntime};

struct Limited {
    // Dropped first, as a host that shows the view does.
    view: Entity<ScriptView>,
    context: VisualTestContext,
    runtime: Rc<ShellRuntime>,
    reached: Rc<RefCell<Vec<LimitReached>>>,
}

/// A view with `init` and `render` as given, drawn once under `limits`.
fn limited(cx: &mut TestAppContext, limits: RuntimeLimits, init: &str, render: &str) -> Limited {
    drawn(cx, Some(limits), init, render)
}

fn drawn(
    cx: &mut TestAppContext,
    limits: Option<RuntimeLimits>,
    init: &str,
    render: &str,
) -> Limited {
    cx.update(crate::init);
    let runtime = ShellRuntime::new_isolated().expect("runtime");
    let reached = Rc::new(RefCell::new(Vec::new()));
    if let Some(limits) = limits {
        let reached = reached.clone();
        runtime.set_limits(limits, move |limit| reached.borrow_mut().push(limit));
    }
    let source = format!(
        r#"
        import {{ View, div }} from "gpui-kit";
        import {{ Button, TextView }} from "gpui-base";
        const work = (ms) => {{ const until = Date.now() + ms; while (Date.now() < until) {{}} }};
        export default class Probe extends View {{
          init(_props, cx) {{ {init} }}
          render(cx) {{ {render} }}
        }}
        "#
    );
    let view_type = runtime.load_source("limits.js", &source).expect("load");
    let window = cx.add_window(|_, _| Empty);
    let mut context = VisualTestContext::from_window(*window.deref(), cx);
    let view = context
        .update(|window, cx| runtime.instantiate_view(&view_type, window, cx))
        .expect("instantiate");
    let mut limited = Limited {
        view,
        context,
        runtime,
        reached,
    };
    limited.draw();
    limited
}

impl Limited {
    fn draw(&mut self) {
        let view = self.view.clone();
        self.context.draw(
            gpui::Point::default(),
            gpui::size(gpui::px(400.), gpui::px(300.)),
            move |_, _| view.into_any_element(),
        );
        self.context.run_until_parked();
    }

    fn tick(&mut self, times: usize) {
        for _ in 0..times {
            self.context
                .executor()
                .advance_clock(Duration::from_millis(1));
            self.context.run_until_parked();
        }
    }

    fn runs(&self) -> bool {
        self.runtime.eval_for_benchmark("0").is_ok()
    }
}

fn milliseconds(count: u64) -> Duration {
    Duration::from_millis(count)
}

#[gpui::test]
fn a_render_past_its_limit_stops_the_runtime(cx: &mut TestAppContext) {
    let limit = milliseconds(50);
    let began = std::time::Instant::now();
    let limited = limited(
        cx,
        RuntimeLimits::new().render(limit),
        "",
        "while (true) {}",
    );

    assert!(began.elapsed() < Duration::from_secs(5), "cut off in time");
    assert_eq!(*limited.reached.borrow(), [LimitReached::Render(limit)]);
    assert!(!limited.runs());
}

/// A host that sets nothing keeps the time limits every runtime has, and a call
/// that passes one fails alone.
#[gpui::test]
fn without_limits_a_long_render_fails_alone(cx: &mut TestAppContext) {
    let limited = drawn(cx, None, "", "while (true) {}");

    let error = limited
        .context
        .read(|cx| limited.view.read(cx).build_error().map(ToString::to_string));
    assert!(error.is_some_and(|error| error.contains("2 s")));
    assert_eq!(*limited.reached.borrow(), []);
    assert!(limited.runs());
}

#[test]
fn the_defaults_are_the_time_limits_every_runtime_has() {
    let seconds = Duration::from_secs;
    let limits = RuntimeLimits::new()
        .render(seconds(2))
        .event(seconds(5))
        .detached(seconds(10));
    assert_eq!(RuntimeLimits::default(), limits);
    assert_eq!((limits.memory, limits.share), (None, None));
    assert_eq!((limits.elements, limits.text), (None, None));
}

/// Each tick is far below the limit for one call.
#[gpui::test]
fn many_short_calls_stop_at_the_share(cx: &mut TestAppContext) {
    let (spent, window) = (milliseconds(500), Duration::from_secs(60));
    let mut limited = limited(
        cx,
        RuntimeLimits::new().share(spent, window),
        "globalThis.ticks = 0; cx.timer.every(1, () => { globalThis.ticks += 1; work(5); });",
        "return div();",
    );
    assert!(limited.runs(), "a script within its share goes on");

    limited.tick(200);

    let share = LimitReached::Share { spent, window };
    assert_eq!(*limited.reached.borrow(), [share]);
    assert!(!limited.runs());
}

#[gpui::test]
fn time_outside_the_window_is_forgotten(cx: &mut TestAppContext) {
    let mut limited = limited(
        cx,
        RuntimeLimits::new().share(milliseconds(500), milliseconds(100)),
        "cx.timer.every(1, () => work(60));",
        "return div();",
    );

    for _ in 0..10 {
        limited.tick(1);
        std::thread::sleep(milliseconds(110));
    }

    assert_eq!(*limited.reached.borrow(), []);
}

/// The runtime and its view are dropped while the heap is still full.
#[gpui::test]
fn a_full_heap_stops_the_runtime_and_it_can_be_dropped(cx: &mut TestAppContext) {
    let bytes = 32 << 20;
    let mut limited = limited(
        cx,
        RuntimeLimits::new().memory(bytes),
        "globalThis.kept = []; cx.spawn(async (cx) => { await cx.sleep(1); for (;;) kept.push(new Array(1e5).fill(1)); });",
        "return div();",
    );

    limited.tick(1);

    assert_eq!(*limited.reached.borrow(), [LimitReached::Memory(bytes)]);
    assert!(!limited.runs());
    drop(limited);
}

#[gpui::test]
fn the_host_hears_when_script_runs(cx: &mut TestAppContext) {
    let limited = limited(cx, RuntimeLimits::new(), "", "return div();");
    let heard = Rc::new(RefCell::new(Vec::new()));
    limited.runtime.on_running({
        let heard = heard.clone();
        move |running| heard.borrow_mut().push(running)
    });

    assert!(limited.runs());
    assert_eq!(*heard.borrow(), [true, false]);

    let failed = limited.runtime.eval_for_benchmark("throw new Error('no')");
    assert!(failed.is_err());
    assert_eq!(*heard.borrow(), [true, false, true, false]);
}

/// The description is thrown away whole, so the window never draws it.
#[gpui::test]
fn a_description_past_its_size_is_not_drawn(cx: &mut TestAppContext) {
    let limited = limited(
        cx,
        RuntimeLimits::new().elements(100),
        "",
        "return div().children(Array.from({ length: 101 }, () => div()));",
    );

    assert_eq!(*limited.reached.borrow(), [LimitReached::Elements(100)]);
    let drawn = limited
        .context
        .read(|cx| limited.view.read(cx).snapshot().is_some());
    assert!(!drawn);
}

/// A template records its body once and copies it on each call.
#[gpui::test]
fn each_use_of_a_template_counts(cx: &mut TestAppContext) {
    let init = "this.row = __template((x) => div().child('0123456789').child(x));";
    let render = |uses: usize| {
        format!("return div().children(Array.from({{ length: {uses} }}, () => this.row('ab')));")
    };

    // The body is made of 3 elements, holding 10 bytes and those given.
    let elements = RuntimeLimits::new().elements(40);
    assert_eq!(
        *limited(cx, elements, init, &render(10)).reached.borrow(),
        []
    );
    assert_eq!(
        *limited(cx, elements, init, &render(20)).reached.borrow(),
        [LimitReached::Elements(40)]
    );
    let text = RuntimeLimits::new().text(150);
    assert_eq!(*limited(cx, text, init, &render(10)).reached.borrow(), []);
    assert_eq!(
        *limited(cx, text, init, &render(20)).reached.borrow(),
        [LimitReached::Text(150)]
    );
}

/// Text counts wherever an element keeps it, and is refused before it is kept.
#[gpui::test]
fn text_counts_wherever_an_element_keeps_it(cx: &mut TestAppContext) {
    let limits = RuntimeLimits::new().text(1000);
    for render in [
        "return div().child(x);",
        "return div().font_family(x);",
        "return div().id(x);",
        "return Button.new(x);",
        "return TextView.markdown('m', x);",
    ] {
        let sized = |size: usize| format!("const x = 'x'.repeat({size}); {render}");
        assert_eq!(*limited(cx, limits, "", &sized(900)).reached.borrow(), []);
        assert_eq!(
            *limited(cx, limits, "", &sized(1001)).reached.borrow(),
            [LimitReached::Text(1000)],
            "{render}"
        );
    }
}

#[gpui::test]
fn text_is_counted_across_elements(cx: &mut TestAppContext) {
    let limits = RuntimeLimits::new().text(1000);
    let render =
        |size: usize| format!("return div().child('x'.repeat({size})).child('y'.repeat(500));");

    assert_eq!(*limited(cx, limits, "", &render(500)).reached.borrow(), []);
    assert_eq!(
        *limited(cx, limits, "", &render(501)).reached.borrow(),
        [LimitReached::Text(1000)]
    );
}

/// The view that is one too many is dropped while the store of views is not
/// borrowed: dropping it reaches back into that store.
#[gpui::test]
fn views_past_the_most_a_runtime_holds_are_an_error(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let runtime = ShellRuntime::new_isolated().expect("runtime");
    let source = r#"
        import { View, div } from "gpui-kit";
        export default class Probe extends View {
          init(_props, cx) { this.child = cx.new(Probe); }
          render() { return div(); }
        }
    "#;
    let view_type = runtime.load_source("views.js", source).expect("load");
    let window = cx.add_window(|_, _| Empty);
    let mut context = VisualTestContext::from_window(*window.deref(), cx);

    let made =
        context.update(|window, cx| runtime.instantiate_view(&view_type, window, cx).map(drop));

    let error = made.expect_err("a view that makes itself has no end");
    assert!(
        error.to_string().contains("retained entity limit"),
        "{error:#}"
    );
}
