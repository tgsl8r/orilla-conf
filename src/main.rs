use orilla::KeybindingAction;
use orilla::prelude::*;

fn run(argv: &[&str]) -> KeybindingAction {
    action::spawn_argv(argv.iter().copied())
}

fn main() {
    // Tags 1-9 and 0 (the tenth tag).
    let tags: Vec<char> = "1234567890".chars().collect();

    let keys: Vec<Keybinding> = vec![
        // --- Session ---
        Keybinding::new(
            Mods::Super | Mods::Shift,
            keysyms::Escape,
            run(&["pkill", "-x", "river"]),
        ),
        Keybinding::new(Mods::Super | Mods::Shift, 't', run(&["theme", "toggle"])),
        // --- Menus ---
        Keybinding::new(Mods::Super, 'a', action::spawn("fuzzel")),
        Keybinding::new(
            Mods::Super | Mods::Shift,
            'a',
            run(&["fuzzel", "--list-executables-in-path"]),
        ),
        Keybinding::new(Mods::Super, keysyms::Escape, action::spawn("menusys")),
        Keybinding::new(Mods::Super, 'n', action::spawn("menunm")),
        Keybinding::new(Mods::Super, 'b', action::spawn("menubt")),
        Keybinding::new(Mods::Super, 'v', action::spawn("menuclip")),
        Keybinding::new(Mods::Super, 's', action::spawn("menushot")),
        // --- Programs ---
        Keybinding::new(Mods::Super, keysyms::Return, action::spawn("footclient")),
        Keybinding::new(
            Mods::Super,
            't',
            run(&["footclient", "tmux", "new-session", "-As", "main"]),
        ),
        Keybinding::new(Mods::Super | Mods::Shift, 'w', action::spawn("firefox")),
        // --- Windows ---
        Keybinding::new(Mods::Super, 'q', action::close()),
        Keybinding::new(Mods::Super, 'z', action::promote()),
        Keybinding::new(Mods::Super, 'm', action::focus_primary()),
        Keybinding::new(Mods::Super, 'j', action::focus_next()),
        Keybinding::new(Mods::Super, 'k', action::focus_prev()),
        Keybinding::new(Mods::Super | Mods::Shift, 'j', action::swap_next()),
        Keybinding::new(Mods::Super | Mods::Shift, 'k', action::swap_prev()),
        // --- Layout (Tall: main area on the left; Full: monocle) ---
        Keybinding::new(Mods::Super, keysyms::space, action::cycle_layout()),
        Keybinding::new(Mods::Super, 'h', action::message(Tall::ShrinkMain)),
        Keybinding::new(Mods::Super, 'l', action::message(Tall::GrowMain)),
        Keybinding::new(
            Mods::Super | Mods::Shift,
            'h',
            action::message(Tall::IncMainCount),
        ),
        Keybinding::new(
            Mods::Super | Mods::Shift,
            'l',
            action::message(Tall::DecMainCount),
        ),
        // --- Tags ---
        Keybinding::new(Mods::Super | Mods::Alt, 'n', action::next_tag()),
        Keybinding::new(Mods::Super | Mods::Alt, 'e', action::prev_tag()),
        Keybinding::new(Mods::Super, keysyms::Tab, action::last_tag()),
        // --- Media keys (no modifier) ---
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioRaiseVolume,
            run(&["tctl", "audio", "up"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioLowerVolume,
            run(&["tctl", "audio", "down"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioMute,
            run(&["tctl", "audio", "mute"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioMicMute,
            run(&["tctl", "audio", "micmute"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_MonBrightnessUp,
            run(&["tctl", "brightness", "up"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_MonBrightnessDown,
            run(&["tctl", "brightness", "down"]),
        ),
        Keybinding::new(
            Mods::Shift,
            keysyms::XF86_MonBrightnessUp,
            run(&["tctl", "brightness", "keyup"]),
        ),
        Keybinding::new(
            Mods::Shift,
            keysyms::XF86_MonBrightnessDown,
            run(&["tctl", "brightness", "keydown"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioMedia,
            run(&["playerctl", "play-pause"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioPlay,
            run(&["playerctl", "play-pause"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioPrev,
            run(&["playerctl", "previous"]),
        ),
        Keybinding::new(
            Mods::empty(),
            keysyms::XF86_AudioNext,
            run(&["playerctl", "next"]),
        ),
    ]
    .into_iter()
    // Super+[tag]: show only that tag.
    .chain(
        tags.iter()
            .map(|&t| Keybinding::new(Mods::Super, t, action::switch_tag(t.to_string()))),
    )
    .chain(tags.iter().map(|&t| {
        Keybinding::new(
            Mods::Super | Mods::Shift,
            t,
            action::shift_tag(t.to_string()),
        )
    }))
    .chain(tags.iter().map(|&t| {
        Keybinding::new(
            Mods::Super | Mods::Ctrl,
            t,
            action::toggle_tag(t.to_string()),
        )
    }))
    .collect();

    let wm = orilla::Orilla::new()
        .tags(tags.iter().map(|&t| t.to_string()).collect())
        .layouts(layout_set![Tall::default(), Full])
        .wrap(Gaps::with(4))
        .borders(
            Borders::new(2, "#9e9e9e80")
                .focused("#008080e6")
                .urgent((3, "#ff0000")),
        )
        .keys(keys);

    if let Err(e) = wm.run() {
        eprintln!("orilla-conf failed: {e}");
        std::process::exit(1);
    }
}
