//! Procedural Sensory & Tactile Feedback primitives (`refractor-ui` v1.55.0 — `REF-5509`..`REF-5510`).
//!
//! Zero external audio assets: provides deterministic synthesis envelopes for glass micro-sounds
//! and cross-platform haptic pulse timings.

/// Opt-in synthesized optical glass micro-audio preset (`REF-5509`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MicroSoundPreset {
    GlassClick,
    HoverTick,
    DetentTick,
    Chime,
    ErrorThud,
}

/// Procedural oscillator synthesis parameters for a [`MicroSoundPreset`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicroAudioSpec {
    pub preset: MicroSoundPreset,
    pub start_freq_hz: f32,
    pub end_freq_hz: f32,
    pub duration_ms: u16,
    pub gain: f32,
}

/// Returns the deterministic procedural envelope for a [`MicroSoundPreset`].
pub const fn synthesize_micro_sound(preset: MicroSoundPreset) -> MicroAudioSpec {
    match preset {
        MicroSoundPreset::GlassClick => MicroAudioSpec {
            preset,
            start_freq_hz: 1480.0,
            end_freq_hz: 620.0,
            duration_ms: 28,
            gain: 0.14,
        },
        MicroSoundPreset::HoverTick => MicroAudioSpec {
            preset,
            start_freq_hz: 2100.0,
            end_freq_hz: 1850.0,
            duration_ms: 14,
            gain: 0.06,
        },
        MicroSoundPreset::DetentTick => MicroAudioSpec {
            preset,
            start_freq_hz: 960.0,
            end_freq_hz: 520.0,
            duration_ms: 18,
            gain: 0.10,
        },
        MicroSoundPreset::Chime => MicroAudioSpec {
            preset,
            start_freq_hz: 880.0,
            end_freq_hz: 1320.0,
            duration_ms: 140,
            gain: 0.12,
        },
        MicroSoundPreset::ErrorThud => MicroAudioSpec {
            preset,
            start_freq_hz: 210.0,
            end_freq_hz: 95.0,
            duration_ms: 95,
            gain: 0.16,
        },
    }
}

/// Tactile haptic impulse pattern (`REF-5510`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HapticPattern {
    Light,
    Medium,
    Rigid,
    Selection,
    Success,
    Error,
}

/// Returns the millisecond vibration pulse sequence (`[on, off, on, ...]`) for a [`HapticPattern`].
pub const fn haptic_pulse_ms(pattern: HapticPattern) -> &'static [u16] {
    match pattern {
        HapticPattern::Light => &[10],
        HapticPattern::Medium => &[20],
        HapticPattern::Rigid => &[12, 18, 12],
        HapticPattern::Selection => &[8],
        HapticPattern::Success => &[14, 36, 22],
        HapticPattern::Error => &[28, 30, 28, 30, 40],
    }
}
