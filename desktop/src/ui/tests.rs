//! The interface driven headlessly: presses, drags and keys on the real view, checked against
//! the state they should change.

use rune::{Env, Key, KeyEvent, Runtime};

use crate::catalog::catalog;
use crate::model::{Pedal, Rig};
use crate::studio::{Pick, Sheet, State};

/// One view at a time: Rune loads the system's mono font the first time text asks for it, and
/// several runtimes doing that at once on parallel test threads can bring the process down.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Window {
    rt: Runtime<State>,
    _turn: std::sync::MutexGuard<'static, ()>,
}
impl std::ops::Deref for Window {
    type Target = Runtime<State>;
    fn deref(&self) -> &Runtime<State> { &self.rt }
}
impl std::ops::DerefMut for Window {
    fn deref_mut(&mut self) -> &mut Runtime<State> { &mut self.rt }
}

fn window(prepare: impl FnOnce(&mut State)) -> Window {
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut s = State::fresh();
    s.started = true;
    prepare(&mut s);
    let mut rt = Runtime::new(s, super::view, (1360.0, 860.0), Env { system_dark: false, scale: 2.0 });
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    Window { rt, _turn: turn }
}

fn settle(rt: &mut Runtime<State>) { for _ in 0..40 { rt.frame(1.0 / 60.0); } }

fn tap(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn drag(rt: &mut Runtime<State>, key: &str, dx: f32, dy: f32) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_down(x, y);
    for i in 1..=12 {
        rt.pointer_move(x + dx * i as f32 / 12.0, y + dy * i as f32 / 12.0);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x + dx, y + dy);
    settle(rt);
}

fn chain(names: &[usize]) -> Rig { Rig::new("Test", -6.0, names.iter().map(|k| Pedal::new(*k, &[])).collect()) }

#[test]
fn next_and_previous_step_through_the_factory_tones() {
    // The header steps with ⌘← and ⌘→ from the menu; Live mode has the buttons.
    let mut rt = window(|s| s.live = true);
    let first = rt.state.rig.name.clone();
    tap(&mut rt, "live-next");
    let second = rt.state.rig.name.clone();
    assert_ne!(first, second);
    assert_eq!(catalog().tone_named(&second), Some(catalog().playable()[1]));
    tap(&mut rt, "live-prev");
    assert_eq!(rt.state.rig.name, first);
}

#[test]
fn a_row_selects_its_effect_and_its_power_button_bypasses_it() {
    let mut rt = window(|s| { s.replace_all(chain(&[0, 2, 18]), None); });
    let id = rt.state.rig.pedals[2].id;
    tap(&mut rt, &format!("fx-{id}"));
    assert_eq!(rt.state.selected, Some(2));
    tap(&mut rt, &format!("power-{id}"));
    assert!(!rt.state.rig.pedals[2].enabled);
    assert!(rt.state.dirty);
    tap(&mut rt, "stage-power");
    assert!(rt.state.rig.pedals[2].enabled);
}

#[test]
fn dragging_a_dial_up_raises_it_and_undo_puts_it_back() {
    let mut rt = window(|s| { s.replace_all(chain(&[2]), None); s.selected = Some(0); });
    let before = rt.state.rig.pedals[0].values[0];
    drag(&mut rt, "ring-0", 0.0, -60.0);
    let after = rt.state.rig.pedals[0].values[0];
    assert!(after > before, "{before} → {after}");
    tap(&mut rt, "undo");
    assert_eq!(rt.state.rig.pedals[0].values[0], before);
    tap(&mut rt, "redo");
    assert_eq!(rt.state.rig.pedals[0].values[0], after);
}

#[test]
fn dragging_an_effect_down_moves_it_in_the_chain() {
    let mut rt = window(|s| { s.replace_all(chain(&[0, 2, 18, 4]), None); });
    let id = rt.state.rig.pedals[0].id;
    drag(&mut rt, &format!("fx-{id}"), 0.0, crate::ui::chain::ROW * 2.0);
    let order: Vec<usize> = rt.state.rig.pedals.iter().map(|p| p.kind).collect();
    assert_eq!(order, vec![2, 18, 0, 4]);
    assert_eq!(rt.state.selected, Some(2));
}

#[test]
fn the_browser_loads_the_card_you_pick() {
    let mut rt = window(|_| {});
    tap(&mut rt, "preset-name");
    assert_eq!(rt.state.sheet, Some(Sheet::Browser));
    // The second preset of the first bank, at the top of the grid.
    let target = catalog().tones_in(&catalog().banks[0])[1];
    tap(&mut rt, &format!("tone-{target}"));
    assert_eq!(rt.state.browser.pick, Some(Pick::Factory(target)));
    tap(&mut rt, "load");
    assert_eq!(rt.state.sheet, None);
    assert_eq!(rt.state.rig.name, catalog().tones[target].name);
}

#[test]
fn scene_pads_switch_scenes_and_keep_each_scenes_values() {
    let mut rt = window(|s| { s.replace_all(chain(&[2]), None); s.selected = Some(0); });
    tap(&mut rt, "scene-1");
    assert_eq!(rt.state.rig.scene, 1);
    drag(&mut rt, "ring-0", 0.0, -60.0);
    let b = rt.state.rig.pedals[0].values[0];
    tap(&mut rt, "scene-0");
    assert_ne!(rt.state.rig.pedals[0].values[0], b);
    tap(&mut rt, "scene-1");
    assert_eq!(rt.state.rig.pedals[0].values[0], b);
}

#[test]
fn the_picker_adds_an_effect_after_the_selected_one() {
    let mut rt = window(|s| { s.replace_all(chain(&[0, 18]), None); s.selected = Some(0); });
    tap(&mut rt, "chain-add-row");
    assert_eq!(rt.state.sheet, Some(Sheet::Picker));
    tap(&mut rt, "pick-17");
    let order: Vec<usize> = rt.state.rig.pedals.iter().map(|p| p.kind).collect();
    assert_eq!(order, vec![0, 17, 18]);
    assert_eq!(rt.state.sheet, None);
}

#[test]
fn settings_change_the_theme() {
    let mut rt = window(|_| {});
    tap(&mut rt, "settings");
    tap(&mut rt, "settings-tabs-1");
    tap(&mut rt, "theme-carbon");
    assert_eq!(rt.state.theme.raw, "carbon");
}

#[test]
fn the_six_themes_of_our_own_are_listed_and_keep_their_second_colour_for_what_is_on() {
    use crate::theme::{self, Appearance, Pal};
    assert_eq!(theme::all().len(), 47);
    for raw in ["slateTangerine", "carbonDuo", "graphiteLimeOrange", "twilightBrass", "inkLime", "slateHoney"] {
        let t = theme::find(raw);
        assert_eq!(t.raw, raw);
        let p = Pal::new(t, Appearance::System, false);
        assert!(p.dark && p.dual && p.on_fill() == p.accent2 && p.accent2 != p.accent, "{raw}");
    }
    // An earlier build's name still means the theme it meant then.
    assert_eq!(theme::find("graphiteLime").raw, "duoLimeViolet");
    let mut rt = window(|_| {});
    tap(&mut rt, "settings");
    tap(&mut rt, "settings-tabs-1");
    assert!(rt.find("theme-slateHoney").is_some(), "Look lists them");
    rt.update(|s, _| s.set_theme("slateHoney"));
    assert_eq!(rt.state.theme.title, "Slate Honey");
}

#[test]
fn live_mode_opens_from_the_rail_and_its_pads_switch_scenes() {
    let mut rt = window(|s| { s.replace_all(chain(&[2, 18]), None); });
    tap(&mut rt, "tool-live");
    assert!(rt.state.live);
    tap(&mut rt, "live-scene-2");
    assert_eq!(rt.state.rig.scene, 2);
    tap(&mut rt, "live-exit");
    assert!(!rt.state.live);
}

fn press(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent { key, mods: Default::default() });
    settle(rt);
}

fn type_in(rt: &mut Runtime<State>, typed: &str) {
    for c in typed.chars() { press(rt, Key::Text(c.to_string())); }
}

fn kind(name: &str) -> usize { catalog().effects.iter().position(|e| e.name == name).expect(name) }

#[test]
fn a_value_field_takes_a_typed_value_and_undo_takes_it_back() {
    let mut rt = window(|s| { s.replace_all(chain(&[kind("Stereo Chorus")]), None); s.selected = Some(0); });
    let before = rt.state.rig.pedals[0].values[2];
    tap(&mut rt, "value-2");
    assert!(rt.state.entry.is_some());
    assert!(rt.find("entry-2").is_some(), "the field opens for typing");
    type_in(&mut rt, "15%");
    assert_eq!(rt.state.entry_edit.text, "15%", "typing replaces the selected value");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.rig.pedals[0].values[2], 15.0);
    assert!(rt.state.entry.is_none());
    tap(&mut rt, "undo");
    assert_eq!(rt.state.rig.pedals[0].values[2], before);
}

#[test]
fn typing_on_a_focused_dial_starts_a_value_and_escape_leaves_it() {
    let mut rt = window(|s| { s.replace_all(chain(&[kind("Three Band EQ")]), None); s.selected = Some(0); });
    tap(&mut rt, "ring-0");
    type_in(&mut rt, "+3");
    assert_eq!(rt.state.entry_edit.text, "+3");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.rig.pedals[0].values[0], 3.0);
    let middle = rt.state.rig.pedals[0].values[1];
    tap(&mut rt, "value-1");
    type_in(&mut rt, "9");
    press(&mut rt, Key::Escape);
    assert!(rt.state.entry.is_none());
    assert_eq!(rt.state.rig.pedals[0].values[1], middle);
}

#[test]
fn text_that_is_not_a_value_is_marked_and_a_click_away_sets_a_good_one() {
    let mut rt = window(|s| { s.replace_all(chain(&[kind("Tape Echo")]), None); s.selected = Some(0); });
    rt.poll = Some(|s: &mut State, _, _| s.entry_blurred());
    tap(&mut rt, "value-0");
    type_in(&mut rt, "fast");
    press(&mut rt, Key::Enter);
    assert!(rt.state.entry.is_some_and(|e| e.invalid), "refused, and still open");
    // Select all and type a time in seconds, then click the stage's empty header.
    press(&mut rt, Key::Command('a'));
    type_in(&mut rt, "0.5s");
    tap(&mut rt, "stage-head");
    assert!(rt.state.entry.is_none());
    assert_eq!(rt.state.rig.pedals[0].values[0], 500.0);
}

#[test]
fn a_preset_of_your_own_takes_a_description() {
    let dir = std::env::temp_dir().join(format!("crankup-rune-describe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.clone();
    let mut rt = window(move |s| s.library = crate::library::Library::new(folder));
    // Save the sound with a description.
    tap(&mut rt, "save");
    assert!(matches!(rt.state.sheet, Some(Sheet::Name { .. })));
    rt.update(|s, _| s.desc_edit = rune::TextEdit::new("  Neck pickup, light touch.  "));
    tap(&mut rt, "name-save");
    let item = rt.state.library.items[0].clone();
    assert_eq!(item.description, "Neck pickup, light touch.");
    assert_eq!(crate::model::Rig::read(&item.path).unwrap().description, "Neck pickup, light touch.");
    // Rewrite it from the browser; the playing preset follows.
    tap(&mut rt, "preset-name");
    tap(&mut rt, "src-mine");
    tap(&mut rt, &format!("mine-{}", item.path.display()));
    tap(&mut rt, "preset-actions");
    rt.resolve_popup(Some("describe")).unwrap();
    settle(&mut rt);
    assert!(matches!(rt.state.sheet, Some(Sheet::Describe(_))));
    rt.update(|s, _| s.desc_edit = rune::TextEdit::new("Bridge pickup."));
    tap(&mut rt, "describe-ok");
    assert_eq!(rt.state.sheet, Some(Sheet::Browser));
    assert_eq!(rt.state.library.items[0].description, "Bridge pickup.");
    assert_eq!(rt.state.rig.description, "Bridge pickup.");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_preset_card_shows_its_whole_chain_as_logos_or_counts_the_rest() {
    use crate::ui::browser::logos_fit;
    // A card's foot holds nine logos a row: two rows take eighteen, or seventeen and a count.
    assert_eq!(logos_fit(6, 240.0, 2), 6);
    assert_eq!(logos_fit(18, 240.0, 2), 18);
    assert_eq!(logos_fit(24, 240.0, 2), 17);
    let first = crate::catalog::catalog().tones.iter().position(|t| t.bank != "Empty Chain").unwrap();
    let rt = window(|s| s.sheet = Some(Sheet::Browser));
    assert!(rt.find(&format!("tone-{first}-chain")).is_some(), "cards show their chains");
}

#[test]
fn an_audio_problem_closes_and_a_missing_device_note_closes_itself() {
    let mut rt = window(|s| s.audio.problem = Some("The audio device stopped.".into()));
    assert!(rt.find("notice").is_some());
    tap(&mut rt, "notice-close");
    assert!(rt.find("notice").is_none(), "closed by hand");
    rt.update(|s, _| s.audio.problem = Some("Choose an audio output in the settings.".into()));
    settle(&mut rt);
    assert!(rt.find("notice").is_some(), "a new problem shows again");

    // A saved interface that is not plugged in: news, gone after ten seconds.
    rt.update(|s, _| {
        s.audio.choice.input_uid = "AppleUSBAudioEngine:Nowhere:1".into();
        s.audio.choice.input_name = Some("Practice Interface".into());
        s.audio.problem = s.audio.stand_in();
        s.age_problem(100.0);
    });
    settle(&mut rt);
    assert!(rt.state.audio.problem.as_deref().is_some_and(|m| m.starts_with("Practice Interface is not connected")));
    assert!(rt.find("notice").is_some());
    rt.update(|s, _| { s.age_problem(105.0); });
    settle(&mut rt);
    assert!(rt.find("notice").is_some(), "still there after five seconds");
    rt.update(|s, _| { s.age_problem(110.5); });
    settle(&mut rt);
    assert!(rt.find("notice").is_none(), "gone after ten");
}

#[test]
fn the_tuner_reads_against_a_tuning_and_a_picked_string() {
    use crate::audio::{TUNINGS, follow, reading, tuning_index};
    let drop_d = &TUNINGS[tuning_index("dropD")];
    assert_eq!(drop_d.name, "Drop D");
    // A low string a little flat reads as the low D, under it.
    let r = reading(72.6, 440.0, drop_d, None);
    assert_eq!((r.name, r.octave, r.string), ("D", 2, Some(0)));
    assert!((r.cents + 19.4).abs() < 0.5, "{}", r.cents);
    // A picked string is measured whatever sounds.
    let r = reading(72.6, 440.0, drop_d, Some(5));
    assert_eq!((r.name, r.octave, r.string), ("E", 4, Some(5)));
    assert!((r.cents + 2620.0).abs() < 5.0, "{}", r.cents);
    // A note halfway between two strings stays on the one heard last; a clearly nearer one wins.
    let standard = &TUNINGS[tuning_index("standard")];
    assert_eq!(follow(220.0, 440.0, standard, Some(4)), Some(4));
    assert_eq!(follow(220.0, 440.0, standard, Some(3)), Some(3));
    assert_eq!(follow(82.4, 440.0, standard, Some(4)), Some(0));
    assert_eq!(follow(220.0, 440.0, &TUNINGS[0], Some(3)), None, "chromatic has no strings");
    // Flats where a tuning is written with them.
    let r = reading(233.1, 440.0, &TUNINGS[tuning_index("halfDown")], None);
    assert_eq!((r.name, r.octave, r.string), ("B♭", 3, Some(4)));
    // Settings from before tunings start on Standard, as does an id this version doesn't know.
    let old: crate::settings::Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(tuning_index(&old.tuner_tuning), 1);
    assert_eq!(tuning_index("nonsense"), 1);

    // In the sheet: the menu changes the tuning, a string locks, and picking it again follows again.
    let mut rt = window(|s| { s.sheet = Some(Sheet::Tuner); s.audio.pitch = 72.6; });
    assert!(rt.find("string-0").is_some(), "Standard shows its strings");
    tap(&mut rt, "tuner-tuning");
    rt.resolve_popup(Some("dropD")).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.audio.tuning, tuning_index("dropD"));
    tap(&mut rt, "string-5");
    assert_eq!(rt.state.audio.string, Some(5));
    tap(&mut rt, "string-5");
    assert_eq!(rt.state.audio.string, None);
    tap(&mut rt, "string-2");
    tap(&mut rt, "string-auto");
    assert_eq!(rt.state.audio.string, None);
    tap(&mut rt, "tuner-tuning");
    rt.resolve_popup(Some("chromatic")).unwrap();
    settle(&mut rt);
    assert!(rt.find("string-0").is_none(), "chromatic shows no strings");
}

#[test]
fn shortcuts_read_as_each_system_writes_them_and_every_command_has_working_keys() {
    use crate::ui::parts::keys_on;
    use rune::KeyPlatform::{Mac, Windows};
    assert_eq!(keys_on("Redo (⇧⌘Z)", Mac), "Redo (⇧⌘Z)");
    assert_eq!(keys_on("Redo (⇧⌘Z)", Windows), "Redo (Ctrl+Shift+Z)");
    assert_eq!(keys_on("Step with ⌘← and ⌘→", Windows), "Step with Ctrl+← and Ctrl+→");
    assert_eq!(keys_on("Play / stop (⌘↩)", Windows), "Play / stop (Ctrl+Enter)");
    assert_eq!(keys_on("Settings (⌘,)", Windows), "Settings (Ctrl+,)");
    assert_eq!(keys_on("⌘1 … ⌘4", Windows), "Ctrl+1 … Ctrl+4");
    // Every command's keys are a menu shortcut on macOS and a chord the window matches on Windows,
    // with no two commands on the same keys.
    let mut seen = Vec::new();
    for (title, _, keys, _) in crate::COMMANDS {
        let Some(k) = keys else { continue };
        let _: rune::Shortcut = k.parse().unwrap_or_else(|_| panic!("{title}: {k} is not a menu shortcut"));
        let chord: rune::Chord = k.parse().unwrap_or_else(|_| panic!("{title}: {k} is not a chord"));
        assert!(!seen.iter().any(|c: &rune::Chord| c.same_keys(&chord, Windows)), "{title}: {k} is taken");
        seen.push(chord);
    }
    assert!(seen.len() >= 25);
}

#[test]
fn a_preset_opened_from_explorer_arrives_as_a_file_link() {
    use std::path::PathBuf;
    assert_eq!(crate::preset_link("file:///C:\\Users\\kc\\My Presets\\Lead Tone.crankup"), Some(PathBuf::from("C:\\Users\\kc\\My Presets\\Lead Tone.crankup")));
    assert_eq!(crate::preset_link("file:///D:\\old\\x.COPPER"), Some(PathBuf::from("D:\\old\\x.COPPER")));
    assert_eq!(crate::preset_link("file:///C:\\notes.txt"), None);
    assert_eq!(crate::preset_link("https://example.com/x.crankup"), None);
}
