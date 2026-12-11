//! What a run took: its time and its tokens, on the card of what it made.

use std::time::Duration;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder,
};

use super::activity::{format_count, format_elapsed};
use crate::strings::ActiveStrings;
use crate::theme::ActiveTheme;

/// What a run cost, as a quiet line on the card of what it made: "1:24 · 14k tok". While the run
/// goes on, pass the time so far each frame (it reads in the text colour then, the faint one
/// once it is done). The tooltip splits the tokens into what went in and what came out.
///
/// ```ignore
/// RunCost::new(("take-cost", index), take.elapsed())
///     .running(take.is_generating())
///     .tokens(take.input_tokens, take.output_tokens)
/// ```
#[derive(IntoElement)]
pub struct RunCost {
    id: ElementId,
    elapsed: Duration,
    running: bool,
    tokens: Option<(u64, u64)>,
}

impl RunCost {
    /// A run that has taken `elapsed`.
    pub fn new(id: impl Into<ElementId>, elapsed: Duration) -> Self {
        Self {
            id: id.into(),
            elapsed,
            running: false,
            tokens: None,
        }
    }

    /// Whether the run is still going, so the time is still counting.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// The tokens it read and wrote.
    pub fn tokens(mut self, input: u64, output: u64) -> Self {
        self.tokens = Some((input, output));
        self
    }
}

/// "12,034": a count with its thousands apart, for a tooltip that has room for the exact figure.
pub fn format_exact(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

impl RenderOnce for RunCost {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut text = format_elapsed(self.elapsed);
        if let Some((input, output)) = self.tokens {
            text.push_str(&format!(" · {} tok", format_count(input + output)));
        }
        let tooltip: Option<SharedString> = self.tokens.map(|(input, output)| {
            cx.strings()
                .tokens_in_out
                .replacen("{}", &format_exact(input), 1)
                .replacen("{}", &format_exact(output), 1)
                .into()
        });
        div()
            .id(self.id)
            .flex_none()
            .font(theme.typography.mono.clone())
            .text_size(theme.typography.size_xs)
            .text_color(if self.running {
                theme.colors.text_muted
            } else {
                theme.colors.text_faint
            })
            .child(text)
            .when_some(tooltip, |line, tooltip| {
                line.tooltip(move |window, cx| {
                    crate::Tooltip::new(tooltip.clone()).build(window, cx)
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::format_exact;

    #[test]
    fn exact_counts_keep_their_thousands_apart() {
        assert_eq!(format_exact(0), "0");
        assert_eq!(format_exact(999), "999");
        assert_eq!(format_exact(12_034), "12,034");
        assert_eq!(format_exact(1_234_567), "1,234,567");
    }
}
