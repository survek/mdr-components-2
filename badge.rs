//! `Badge`: a short label, such as a status or a version.

use mdr_sdk::prelude::*;

/// Props for `Badge`.
#[derive(Deserialize, JsonSchema)]
pub struct BadgeProps {
    /// The text, e.g. "beta".
    pub label: String,
    /// `info` (default), `ok`, `warn` or `bad`.
    #[serde(default)]
    pub kind: Option<String>,
}

impl BadgeProps {
    /// (web classes, terminal color) for the kind.
    fn look(&self) -> (&'static str, &'static str) {
        match self.kind.as_deref() {
            Some("ok") => ("bg-green-100 text-green-800", "green"),
            Some("warn") => ("bg-amber-100 text-amber-800", "yellow"),
            Some("bad") => ("bg-red-100 text-red-800", "red"),
            _ => ("bg-indigo-100 text-indigo-800", "accent"),
        }
    }
}

/// A short label, such as a status or a version.
pub struct Badge;

impl Component for Badge {
    type Props = BadgeProps;

    fn web(p: &BadgeProps, _cx: &Cx) -> Node {
        let (classes, _) = p.look();
        let class = format!("rounded px-2 py-0.5 text-xs font-semibold {classes}");
        view! { <span class={class}>{&p.label}</span> }
    }

    fn tui(p: &BadgeProps, _cx: &Cx) -> Option<Node> {
        let (_, color) = p.look();
        Some(view! { <Text color={color} bold>"[" {&p.label} "]"</Text> })
    }

    fn text(p: &BadgeProps, _cx: &Cx) -> Option<String> {
        Some(format!("[{}]", p.label))
    }
}

mdr_sdk::component!(Badge);
