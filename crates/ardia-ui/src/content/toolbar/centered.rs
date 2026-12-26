use ardia_theme::layout::toolbar::ToolbarRow;

use super::FieldButtons;

pub const CENTERED_TEXT_MIN_WIDTH: f32 = 72.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextInsets {
    pub left: f32,
    pub right: f32,
}

pub(super) fn trail(
    row: &ToolbarRow,
    buttons: FieldButtons,
    tools: bool,
    capture: bool,
) -> f32 {
    let count = buttons.count() + 3 * usize::from(tools) + usize::from(capture);
    count as f32 * row.field_button + row.field_button_inset()
}

pub fn centered_insets(width: f32, lead: f32, trail: f32, widest_trail: f32) -> Option<TextInsets> {
    let fits = width - 2.0 * lead.max(widest_trail) >= CENTERED_TEXT_MIN_WIDTH;
    fits.then(|| TextInsets {
        left: (trail - lead).max(0.0),
        right: (lead - trail).max(0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_keeps_its_center_whatever_shows_beside_it() {
        for lead in [0.0, 10.0, 47.0] {
            for trail in [2.0, 26.0, 98.0, 146.0] {
                let insets = centered_insets(600.0, lead, trail, 146.0).expect("room to center");
                let left = lead + insets.left;
                let right = 600.0 - trail - insets.right;
                assert_eq!((left + right) / 2.0, 300.0, "{lead} and {trail}");
            }
        }
    }

    #[test]
    fn a_field_centers_only_when_the_text_fits_beside_every_button_a_hover_shows() {
        let narrowest = 2.0 * 98.0 + CENTERED_TEXT_MIN_WIDTH;
        for trail in [2.0, 98.0] {
            assert!(centered_insets(narrowest, 10.0, trail, 98.0).is_some());
            assert_eq!(centered_insets(narrowest - 1.0, 10.0, trail, 98.0), None);
        }
    }
}
