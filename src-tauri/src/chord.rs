use enigo::{Direction, Enigo, Key, Keyboard};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordKey {
    Alt,
    Shift,
    Meta,
    Control,
    C,
    V,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordAction {
    Press,
    Click,
    Release,
}

pub trait KeyInjector {
    fn send(&mut self, key: ChordKey, action: ChordAction) -> Result<(), String>;
}

/// Modifiers a global hotkey can leave physically held when its handler fires.
const STRAY_MODIFIERS: [ChordKey; 4] = [
    ChordKey::Alt,
    ChordKey::Shift,
    ChordKey::Meta,
    ChordKey::Control,
];

/// Send a modifier+key chord to the foreground window.
///
/// Stray modifiers are released first. Without this, a hotkey such as
/// Ctrl+Alt+F leaves Alt held and the target app receives Ctrl+Alt+C
/// instead of Ctrl+C, silently ignoring it.
pub fn send_chord(
    injector: &mut dyn KeyInjector,
    modifier: ChordKey,
    key: ChordKey,
) -> Result<(), String> {
    for stray in STRAY_MODIFIERS {
        // Releasing a key that is not held may error. Harmless, ignore.
        let _ = injector.send(stray, ChordAction::Release);
    }

    injector.send(modifier, ChordAction::Press)?;
    injector.send(key, ChordAction::Click)?;
    injector.send(modifier, ChordAction::Release)
}

pub struct EnigoInjector<'a> {
    enigo: &'a mut Enigo,
}

impl<'a> EnigoInjector<'a> {
    pub fn new(enigo: &'a mut Enigo) -> Self {
        Self { enigo }
    }
}

fn to_enigo_key(key: ChordKey) -> Key {
    match key {
        ChordKey::Alt => Key::Alt,
        ChordKey::Shift => Key::Shift,
        ChordKey::Meta => Key::Meta,
        ChordKey::Control => Key::Control,
        ChordKey::C => Key::C,
        ChordKey::V => Key::V,
    }
}

fn to_enigo_action(action: ChordAction) -> Direction {
    match action {
        ChordAction::Press => Direction::Press,
        ChordAction::Click => Direction::Click,
        ChordAction::Release => Direction::Release,
    }
}

impl KeyInjector for EnigoInjector<'_> {
    fn send(&mut self, key: ChordKey, action: ChordAction) -> Result<(), String> {
        self.enigo
            .key(to_enigo_key(key), to_enigo_action(action))
            .map_err(|e| format!("{e:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct RecordingInjector {
        calls: Vec<(ChordKey, ChordAction)>,
    }

    impl KeyInjector for RecordingInjector {
        fn send(&mut self, key: ChordKey, action: ChordAction) -> Result<(), String> {
            self.calls.push((key, action));
            Ok(())
        }
    }

    #[test]
    fn releases_every_stray_modifier_before_pressing_the_chord_modifier() {
        let mut recorder = RecordingInjector::default();

        send_chord(&mut recorder, ChordKey::Control, ChordKey::C).unwrap();

        let first_press = recorder
            .calls
            .iter()
            .position(|(_, action)| *action == ChordAction::Press)
            .expect("chord must press its modifier");

        let released_before: Vec<ChordKey> = recorder.calls[..first_press]
            .iter()
            .map(|(key, action)| {
                assert_eq!(*action, ChordAction::Release);
                *key
            })
            .collect();

        // Literal expectations, independent of STRAY_MODIFIERS. If that
        // constant shrinks, this test must still fail.
        for stray in [
            ChordKey::Alt,
            ChordKey::Shift,
            ChordKey::Meta,
            ChordKey::Control,
        ] {
            assert!(
                released_before.contains(&stray),
                "{stray:?} must be released before the chord modifier is pressed"
            );
        }
    }

    #[test]
    fn sends_press_click_release_in_order() {
        let mut recorder = RecordingInjector::default();

        send_chord(&mut recorder, ChordKey::Control, ChordKey::C).unwrap();

        let tail = recorder.calls[recorder.calls.len() - 3..].to_vec();

        assert_eq!(
            tail,
            vec![
                (ChordKey::Control, ChordAction::Press),
                (ChordKey::C, ChordAction::Click),
                (ChordKey::Control, ChordAction::Release),
            ]
        );
    }
}
