//! Keyboard navigation, IME composition guards, and keyboard-only focus ring contracts
//! (`RUI-12` / ADR-0002 & ADR-0006).

use refractor_tokens::PrismTheme;

/// Logical keyboard actions handled across Refractor interactive controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyAction {
    Enter,
    Escape,
    Space,
    Tab,
    ShiftTab,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    PageUp,
    PageDown,
    Backspace,
}

/// Raw keyboard event state with IME composition awareness (ADR-0002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardEvent {
    pub action: KeyAction,
    /// `true` while an Input Method Editor (CJK/dead-key) composition is active.
    pub is_composing: bool,
    pub disabled: bool,
}

impl KeyboardEvent {
    pub const fn new(action: KeyAction) -> Self {
        Self {
            action,
            is_composing: false,
            disabled: false,
        }
    }

    pub const fn composing(mut self, is_composing: bool) -> Self {
        self.is_composing = is_composing;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Guards text-input and overlay keyboard handlers against premature firing during IME
/// composition or when a control is disabled (Rust equivalent of `@refractor/no-unguarded-ime-keydown`).
pub const fn should_handle_key(event: KeyboardEvent) -> bool {
    if event.disabled {
        return false;
    }
    if event.is_composing && matches!(event.action, KeyAction::Enter | KeyAction::Escape) {
        return false;
    }
    true
}

/// Computes the next roving-tabindex selection in a list/menu/tab strip with wrap-around.
pub fn roving_next_index(current: usize, len: usize, action: KeyAction) -> usize {
    if len == 0 {
        return 0;
    }
    let clamped = current.min(len - 1);
    match action {
        KeyAction::ArrowDown | KeyAction::ArrowRight => (clamped + 1) % len,
        KeyAction::ArrowUp | KeyAction::ArrowLeft => (clamped + len - 1) % len,
        KeyAction::Home => 0,
        KeyAction::End => len - 1,
        _ => clamped,
    }
}

/// Keyboard-only focus ring specification honoring ADR-0006 (`:focus-visible` contract).
#[derive(Debug, Clone, PartialEq)]
pub struct FocusRingSpec {
    pub visible: bool,
    pub color: String,
    pub width_px: f32,
    pub offset_px: f32,
}

impl FocusRingSpec {
    /// Returns a visible focus ring ONLY when focused via keyboard navigation (never pointer click).
    pub fn from_theme(theme: &PrismTheme, is_focused: bool, via_keyboard: bool) -> Self {
        Self {
            visible: is_focused && via_keyboard,
            color: theme.palette.primary.main.clone(),
            width_px: 2.0,
            offset_px: 2.0,
        }
    }
}

/// Roving tabindex orientation for arrow-key focus management (`REF-5502`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RovingOrientation {
    Horizontal,
    #[default]
    Vertical,
    Both,
}

/// Advances roving tabindex skipping disabled items, honoring orientation and wrap-around.
pub fn roving_next_enabled_index(
    current: usize,
    disabled: &[bool],
    action: KeyAction,
    orientation: RovingOrientation,
) -> usize {
    let len = disabled.len();
    if len == 0 || disabled.iter().all(|&d| d) {
        return 0;
    }
    let clamped = current.min(len - 1);
    let step: isize = match (orientation, action) {
        (RovingOrientation::Horizontal | RovingOrientation::Both, KeyAction::ArrowRight)
        | (RovingOrientation::Vertical | RovingOrientation::Both, KeyAction::ArrowDown) => 1,
        (RovingOrientation::Horizontal | RovingOrientation::Both, KeyAction::ArrowLeft)
        | (RovingOrientation::Vertical | RovingOrientation::Both, KeyAction::ArrowUp) => -1,
        (_, KeyAction::Home) => {
            return disabled.iter().position(|&d| !d).unwrap_or(0);
        }
        (_, KeyAction::End) => {
            return disabled.iter().rposition(|&d| !d).unwrap_or(0);
        }
        _ => return clamped,
    };

    for offset in 1..=len {
        let idx = if step > 0 {
            (clamped + offset) % len
        } else {
            (clamped + len - (offset % len)) % len
        };
        if !disabled.get(idx).copied().unwrap_or(true) {
            return idx;
        }
    }
    clamped
}

/// Finds the first enabled item matching a case-insensitive typeahead prefix (`REF-5502`).
pub fn roving_typeahead_index(
    labels: &[&str],
    disabled: &[bool],
    prefix: &str,
    start_after: usize,
) -> Option<usize> {
    if labels.is_empty() || prefix.is_empty() {
        return None;
    }
    let needle = prefix.to_ascii_lowercase();
    let len = labels.len();
    for offset in 1..=len {
        let idx = (start_after + offset) % len;
        if disabled.get(idx).copied().unwrap_or(false) {
            continue;
        }
        if labels[idx].to_ascii_lowercase().starts_with(&needle) {
            return Some(idx);
        }
    }
    None
}

/// ARIA live-region politeness channel (`REF-5504`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LiveAnnouncerPoliteness {
    #[default]
    Polite,
    Assertive,
}

/// Dedicated polite & assertive live-region announcer with duplicate-message nudging (`REF-5504`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiveAnnouncer {
    pub polite_message: String,
    pub assertive_message: String,
    polite_seq: u64,
    assertive_seq: u64,
}

impl LiveAnnouncer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Publishes an announcement; identical back-to-back messages append a zero-width nudge
    /// so screen readers re-announce repeated state updates.
    pub fn announce(&mut self, message: &str, politeness: LiveAnnouncerPoliteness) {
        let trimmed = message.trim();
        if trimmed.is_empty() {
            return;
        }
        match politeness {
            LiveAnnouncerPoliteness::Polite => {
                self.polite_seq = self.polite_seq.saturating_add(1);
                if self.polite_message == trimmed {
                    self.polite_message = format!("{trimmed}\u{200B}");
                } else {
                    trimmed.clone_into(&mut self.polite_message);
                }
            }
            LiveAnnouncerPoliteness::Assertive => {
                self.assertive_seq = self.assertive_seq.saturating_add(1);
                if self.assertive_message == trimmed {
                    self.assertive_message = format!("{trimmed}\u{200B}");
                } else {
                    trimmed.clone_into(&mut self.assertive_message);
                }
            }
        }
    }

    pub const fn sequence(&self, politeness: LiveAnnouncerPoliteness) -> u64 {
        match politeness {
            LiveAnnouncerPoliteness::Polite => self.polite_seq,
            LiveAnnouncerPoliteness::Assertive => self.assertive_seq,
        }
    }
}

/// Headless disclosure behavioral state (`REF-5505`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeadlessDisclosureState {
    pub open: bool,
    pub disabled: bool,
}

impl HeadlessDisclosureState {
    pub const fn new(open: bool) -> Self {
        Self {
            open,
            disabled: false,
        }
    }

    pub const fn toggle(&mut self) -> bool {
        if !self.disabled {
            self.open = !self.open;
        }
        self.open
    }
}

/// Headless tabs behavioral state (`REF-5505`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeadlessTabsState {
    pub active_index: usize,
    pub count: usize,
}

impl HeadlessTabsState {
    pub const fn new(count: usize, active_index: usize) -> Self {
        let clamped = if count == 0 {
            0
        } else if active_index >= count {
            count - 1
        } else {
            active_index
        };
        Self {
            active_index: clamped,
            count,
        }
    }

    pub fn handle_key(&mut self, action: KeyAction) -> usize {
        self.active_index = roving_next_index(self.active_index, self.count, action);
        self.active_index
    }
}
