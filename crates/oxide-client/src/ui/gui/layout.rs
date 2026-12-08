//! Where each screen's buttons are and what they do.

use super::*;

/// Adds a button: its rectangle, label, whether it can be pressed, and what it does.
type Add<'a> = dyn FnMut([f32; 4], &str, bool, Action) + 'a;

pub(super) fn buttons(gui: &Gui, w: f32, h: f32) -> Vec<Button> {
    let screen = gui.screen;
    let x = w / 2. - 100.;
    let mut b = Vec::new();
    let mut add = |rect, label: &str, enabled, action| {
        b.push(Button {
            rect,
            label: label.to_owned(),
            enabled,
            action,
        })
    };
    #[cfg(debug_assertions)]
    if screen == Screen::Shaders {
        options_nav_buttons(gui, &mut add, w, h);
        options_panel_buttons(gui, &mut add, w, h);
        return b;
    }
    if gui.pending_link.is_some() {
        add(
            [w / 2. - 104., h / 2. + 30., 100., 20.],
            "Open website",
            true,
            Action::OpenChatLink,
        );
        add(
            [w / 2. + 4., h / 2. + 30., 100., 20.],
            "Cancel",
            true,
            Action::CancelChatLink,
        );
        return b;
    }
    if let Some((_, settings)) = screen.minimap_settings() {
        minimap_buttons(gui, &mut add, w, h, settings);
        return b;
    }
    match screen {
        Screen::Sign => add(
            [x, h / 4. + 120., 200., 20.],
            "Done",
            true,
            Action::SignDone,
        ),
        Screen::Main => main_menu_buttons(&mut add, w, h),
        Screen::Credits => credits_buttons(&mut add, w, h),
        Screen::Multiplayer => server_list_buttons(gui, &mut add, w, h),
        Screen::SaveLogin => save_login_buttons(&mut add, w, h),
        Screen::LoginSettings => login_settings_buttons(gui, &mut add, w, h),
        Screen::DeleteServer => delete_server_buttons(&mut add, w),
        Screen::EditServer => edit_server_buttons(gui, &mut add, w, h),
        Screen::DirectConnect => direct_connect_buttons(gui, &mut add, w, h),
        Screen::Connecting if gui.connect_stage < 2 => add(
            [x, (h / 4.).floor() + 132., 200., 20.],
            "Cancel",
            true,
            Action::Cancel,
        ),
        Screen::Sleep => add([x, h - 40., 200., 20.], "Leave Bed", true, Action::LeaveBed),
        Screen::Death => death_buttons(&mut add, w, h),
        Screen::Respawning => add(
            [x, h / 4. + 96., 200., 20.],
            "Title menu",
            true,
            Action::Main,
        ),
        Screen::Error => add(
            [x, (h / 4.).floor() + 132., 200., 20.],
            "Back to title screen",
            true,
            Action::Main,
        ),
        Screen::MissingTextures => missing_textures_buttons(&mut add, w, h),
        Screen::Pause => pause_buttons(gui, &mut add, w, h),
        Screen::Options => {
            options_nav_buttons(gui, &mut add, w, h);
            options_panel_buttons(gui, &mut add, w, h);
        }
        Screen::Performance => {
            options_nav_buttons(gui, &mut add, w, h);
            options_panel_buttons(gui, &mut add, w, h);
        }
        Screen::TouchLayout => touch_layout_buttons(&mut add, w, h),
        Screen::VideoSettings | Screen::MultiplayerSettings | Screen::OxideSettings => {
            settings_buttons(gui, &mut add, w, h)
        }
        Screen::Waypoints => waypoints_buttons(gui, &mut add, w, h),
        Screen::AddWaypoint => add_waypoint_buttons(gui, &mut add, w, h),
        Screen::LogoText => {
            add([x, h - 52., 98., 20.], "Save", true, Action::SaveLogoText);
            add(
                [x + 102., h - 52., 98., 20.],
                "Cancel",
                true,
                Action::CancelLogoText,
            );
        }
        Screen::PetName => {
            add([x, h - 52., 98., 20.], "Save", true, Action::SavePetName);
            add(
                [x + 102., h - 52., 98., 20.],
                "Cancel",
                true,
                Action::CancelPetName,
            );
        }
        Screen::Controls => controls_buttons(gui, &mut add, w, h),
        Screen::ItemsOptions => item_options_buttons(gui, &mut add, w, h),
        Screen::ItemsControls => item_controls_buttons(gui, &mut add, w, h),
        Screen::ItemsTabs => item_tabs_buttons(gui, &mut add, w, h),
        // GuiSelectWorld.initButtons.
        Screen::Singleplayer => world_list_buttons(gui, &mut add, w, h),
        Screen::TexturePacks => texture_packs_buttons(&mut add, w, h),
        // GuiCreateWorld and GuiRenameWorld: the first button wants a name.
        Screen::CreateWorld | Screen::RenameWorld => world_form_buttons(gui, &mut add, w, h),
        // GuiYesNo's two GuiSmallButtons.
        Screen::DeleteWorld => delete_world_buttons(&mut add, w, h),
        // GuiStats.func_27130_k: a tab with nothing counted can't be opened.
        Screen::Statistics => statistics_buttons(gui, &mut add, w, h),
        Screen::Achievements => {
            add(
                [(w / 2.).floor() + 24., (h / 2.).floor() + 74., 80., 20.],
                "Done",
                true,
                Action::Resume,
            );
        }
        _ => {}
    }
    b
}

fn main_menu_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    let y = h / 4. + 48.;
    add(
        [x, y, 200., 20.],
        "Singleplayer",
        true,
        Action::Singleplayer,
    );
    add(
        [x, y + 24., 200., 20.],
        "Multiplayer",
        true,
        Action::Multiplayer,
    );
    add(
        [x, y + 48., 200., 20.],
        "Texture Packs",
        true,
        Action::TexturePacks,
    );
    add([x, y + 84., 98., 20.], "Options...", true, Action::Options);
    add(
        [x + 102., y + 84., 98., 20.],
        "Quit Game",
        true,
        Action::Quit,
    );
}

fn credits_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2.;
    for (row, (label, url)) in [
        ("Leo Hennessy (LeowFlow)", "https://github.com/LeowFlow"),
        (
            "Alex King (moderatorman)",
            "https://github.com/moderatorman",
        ),
        (
            "AlphaPlace-Official",
            "https://github.com/AlphaPlace-Official",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        add(
            [x - 122., 43. + row as f32 * 29., 244., 25.],
            label,
            true,
            Action::OpenCredit(url),
        );
    }
    // Below the contributors, with the other third-party credits; wider, for its long URL.
    add(
        [x - 145., 132., 290., 25.],
        "Legacypack by nSpace",
        true,
        Action::OpenCredit("https://modrinth.com/resourcepack/legacypack"),
    );
    add(
        [x - 100., h - 40., 200., 20.],
        "Done",
        true,
        Action::CreditsDone,
    );
}

fn server_list_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    for (i, top, _) in gui.server_layout(h) {
        add(
            [w / 2. - 150., top, 270., SERVER_ROW_HEIGHT - 1.],
            "",
            true,
            Action::ServerSelect(i),
        );
        add(
            [w / 2. + 122., top + 13., 18., 18.],
            "",
            true,
            Action::ServerDetails(i),
        );
        if gui.server_expanded == Some(i) {
            add(
                [w / 2. + 38., top + gui.server_height(i) - 23., 100., 20.],
                "Auto Login...",
                true,
                Action::LoginSettings(i),
            );
        }
    }
    add(
        [w / 2. - 150., h - 46., 98., 20.],
        "Join Server",
        gui.server_selected.is_some(),
        Action::ServerJoin,
    );
    add(
        [w / 2. - 49., h - 46., 98., 20.],
        "Direct Connect",
        true,
        Action::DirectConnect,
    );
    add(
        [w / 2. + 52., h - 46., 98., 20.],
        "Add Server",
        true,
        Action::ServerAdd,
    );
    let editable = gui
        .server_selected
        .and_then(|i| gui.servers.saved_index(i))
        .is_some();
    add(
        [w / 2. - 150., h - 22., 72., 20.],
        "Edit",
        editable,
        Action::ServerEdit,
    );
    add(
        [w / 2. - 74., h - 22., 72., 20.],
        "Delete",
        editable,
        Action::ServerDelete,
    );
    add(
        [w / 2. + 78., h - 22., 72., 20.],
        "Cancel",
        true,
        Action::Main,
    );
    add(
        [w / 2. + 2., h - 22., 72., 20.],
        "Refresh",
        true,
        Action::ServerRefresh,
    );
}

fn save_login_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    add(
        [x, h / 6. + 128., 98., 20.],
        "Save Password",
        true,
        Action::LoginAccept,
    );
    add(
        [x + 102., h / 6. + 128., 98., 20.],
        "Not Now",
        true,
        Action::LoginDecline,
    );
}

fn login_settings_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    add(
        [x, 122., 200., 20.],
        if gui.login_enabled {
            "Auto Login: ON"
        } else {
            "Auto Login: OFF"
        },
        true,
        Action::LoginToggle,
    );
    add(
        [x, h - 48., 64., 20.],
        "Save",
        gui.login_saved || !gui.input.is_empty(),
        Action::LoginSave,
    );
    add(
        [x + 68., h - 48., 64., 20.],
        "Delete",
        gui.login_saved,
        Action::LoginDelete,
    );
    add(
        [x + 136., h - 48., 64., 20.],
        "Cancel",
        true,
        Action::LoginBack,
    );
}

fn delete_server_buttons(add: &mut Add<'_>, w: f32) {
    let x = w / 2. - 100.;
    add(
        [x, 120., 98., 20.],
        "Delete",
        true,
        Action::ServerDeleteConfirm,
    );
    add(
        [x + 102., 120., 98., 20.],
        "Cancel",
        true,
        Action::ServerBack,
    );
}

fn edit_server_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    let version = gui
        .server_version
        .map_or("Auto", crate::protocol::Version::name);
    add(
        [x, h / 2. + 24., 200., 20.],
        &format!("Version: {version}"),
        true,
        Action::ServerVersion,
    );
    add(
        [x, h / 2. + 48., 98., 20.],
        "Done",
        !gui.server_name.trim().is_empty() && !gui.address.trim().is_empty(),
        Action::ServerSave,
    );
    add(
        [x + 102., h / 2. + 48., 98., 20.],
        "Cancel",
        true,
        Action::ServerBack,
    );
}

fn direct_connect_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    let top = (h / 4.).floor();
    add(
        [x, top + 108., 200., 20.],
        "Connect",
        !gui.address.trim().is_empty(),
        Action::Connect,
    );
    add(
        [x, top + 132., 200., 20.],
        "Cancel",
        true,
        Action::ServerBack,
    );
}

fn death_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    add(
        [x, h / 4. + 72., 200., 20.],
        "Respawn",
        true,
        Action::Respawn,
    );
    add(
        [x, h / 4. + 96., 200., 20.],
        "Title menu",
        true,
        Action::Main,
    );
}

fn pause_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    let y = h / 4. - 16.;
    add(
        [x, y + 24., 200., 20.],
        "Back to game",
        true,
        Action::Resume,
    );
    add(
        [x, y + 48., 98., 20.],
        "Achievements",
        true,
        Action::Achievements,
    );
    add(
        [x + 102., y + 48., 98., 20.],
        "Statistics",
        true,
        Action::Statistics,
    );
    add([x, y + 96., 98., 20.], "Options...", true, Action::Options);
    add(
        [x + 102., y + 96., 98., 20.],
        "Texture Packs...",
        true,
        Action::TexturePacks,
    );
    add(
        [x, y + 120., 200., 20.],
        if gui.own_world {
            "Save and quit to title"
        } else {
            "Disconnect"
        },
        true,
        Action::Disconnect,
    );
}

/// The controls the layout editor moves, in its order: six buttons, then the stick.
pub(super) const EDITOR_CONTROLS: [&str; 7] = [
    "Jump",
    "Sneak",
    "Mine",
    "Use",
    "Inventory",
    "Pause",
    "Walk",
];

/// Where the touch controls sit in the layout editor, in GUI pixels. It uses the
/// same units as the game's GUI-scaled layout, so saved offsets line up.
pub(super) fn editor_rects(
    (width, height): (f32, f32),
    offsets: &[[f32; 2]; 7],
) -> [[f32; 4]; 7] {
    let (edge, size, gap) = (16., 64., 12.);
    let (top, floor) = ([104., 36.], height - 50.);
    let (right, inner) = (width - edge - size, width - edge - 2. * size - gap);
    let mut rects = [
        [right, floor - size, size, size],
        [inner, floor - size, size, size],
        [right, floor - 2. * size - gap, size, size],
        [inner, floor - 2. * size - gap, size, size],
        [edge + top[0] + gap, edge, top[0], top[1]],
        [edge, edge, top[0], top[1]],
        // The stick: a ring around the place the thumb starts from.
        [edge, floor - 128., 128., 128.],
    ];
    for (rect, offset) in rects.iter_mut().zip(offsets) {
        rect[0] += offset[0];
        rect[1] += offset[1];
    }
    rects
}

/// The left column of the Options screen: the title, a button per category and Done.
pub(super) fn options_nav(w: f32, h: f32) -> [f32; 4] {
    let width = (w * 0.3).clamp(88., 112.);
    [6., 6., width, h - 12.]
}

/// The right column: the chosen category's settings.
pub(super) fn options_panel(w: f32, h: f32) -> [f32; 4] {
    let [x, y, width, height] = options_nav(w, h);
    let left = x + width + 6.;
    [left, y, w - left - 6., height]
}

/// How many setting rows fit under the panel's header.
pub(super) fn options_visible_rows(h: f32) -> usize {
    ((h - 12. - 30. - 6.) / 24.).floor().max(1.) as usize
}

/// How many category buttons fit in the left column.
pub(super) fn options_nav_visible(h: f32) -> usize {
    ((h - 12. - 30. - 30.) / 27.).floor().max(1.) as usize
}

/// Every row the right-hand panel offers, before scrolling.
fn options_rows(gui: &Gui) -> Vec<(String, Action)> {
    use crate::settings::Setting;
    let mut rows = Vec::new();
    fn add_setting(rows: &mut Vec<(String, Action)>, gui: &Gui, setting: crate::settings::Setting) {
        let action = if setting == crate::settings::Setting::SmoothLighting {
            Action::ToggleSmoothLighting
        } else {
            Action::Change(setting)
        };
        rows.push((gui.options.label(setting), action));
    }
    match gui.screen {
        Screen::Performance => {
            for setting in Setting::PERFORMANCE {
                add_setting(&mut rows, gui, setting);
            }
            add_setting(&mut rows, gui, Setting::GraphicsQuality);
        }
        #[cfg(debug_assertions)]
        Screen::Shaders => {
            let menu = &gui.debug_shaders;
            for (index, entry) in menu.entries.iter().enumerate() {
                let label = if entry.name.chars().count() > 32 {
                    format!("{}...", entry.name.chars().take(29).collect::<String>())
                } else {
                    entry.name.clone()
                };
                rows.push((label, Action::ShaderSelect(index)));
            }
            rows.push(("Off".into(), Action::ShaderOff));
            rows.push(("Reload".into(), Action::ShaderReload));
            rows.push(("< Previous page".into(), Action::ShaderPage(false)));
            rows.push(("Next page >".into(), Action::ShaderPage(true)));
            rows.push(("Refresh".into(), Action::ShaderRefresh));
        }
        Screen::Options => match gui.options_tab {
            GENERAL_TAB => {
                add_setting(&mut rows, gui, Setting::Difficulty);
                add_setting(&mut rows, gui, Setting::Fov);
            }
            TOUCH_TAB => {
                add_setting(&mut rows, gui, Setting::TouchSensitivity);
                rows.push(("Change Layout...".into(), Action::TouchLayout));
            }
            SOUNDS_TAB => {
                add_setting(&mut rows, gui, Setting::Music);
                add_setting(&mut rows, gui, Setting::Sound);
            }
            VIDEO_TAB => {
                add_setting(&mut rows, gui, Setting::CloudHeight);
                add_setting(&mut rows, gui, Setting::HandFov);
                add_setting(&mut rows, gui, Setting::Brightness);
                rows.push(("Performance...".into(), Action::Performance));
                #[cfg(debug_assertions)]
                rows.push(("Shaders...".into(), Action::Shaders));
                add_setting(&mut rows, gui, Setting::SmoothZoom);
                add_setting(&mut rows, gui, Setting::Graphics);
                add_setting(&mut rows, gui, Setting::RenderDistance);
                add_setting(&mut rows, gui, Setting::SmoothLighting);
                add_setting(&mut rows, gui, Setting::Anaglyph);
                add_setting(&mut rows, gui, Setting::ViewBobbing);
                add_setting(&mut rows, gui, Setting::InvertScreen);
            }
            OXIDE_TAB => {
                for setting in Setting::OXIDE {
                    add_setting(&mut rows, gui, setting);
                }
                rows.push(("Edit 3D Logo Text...".into(), Action::EditLogoText));
                rows.push(("Minimap Settings...".into(), Action::MinimapSettings));
                rows.push(("HowManyItems...".into(), Action::ItemsSettings));
                rows.push(("Credits...".into(), Action::Credits));
                rows.push(("Pet Name...".into(), Action::EditPetName));
            }
            _ => {
                for setting in Setting::MULTIPLAYER {
                    add_setting(&mut rows, gui, setting);
                }
                add_setting(&mut rows, gui, Setting::DisableOsmCosmetics);
                rows.push((
                    if gui.appearance_cache_busy {
                        "Clearing Cache...".into()
                    } else {
                        "Clear Skin/Cloak Cache".into()
                    },
                    Action::ClearAppearanceCache,
                ));
            }
        },
        _ => {}
    }
    rows
}

pub(super) fn options_row_count(gui: &Gui) -> usize {
    options_rows(gui).len()
}

fn options_nav_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let [x, y, width, height] = options_nav(w, h);
    let tab_height = 24.;
    let gap = 3.;
    let visible = options_nav_visible(h);
    let start = gui
        .options_nav_scroll
        .min(OPTIONS_TABS.len().saturating_sub(visible));
    for (row, (index, label)) in OPTIONS_TABS.iter().enumerate().skip(start).take(visible).enumerate()
    {
        add(
            [
                x + 4.,
                y + 30. + row as f32 * (tab_height + gap),
                width - 8.,
                tab_height,
            ],
            label,
            true,
            Action::OptionsTab(index),
        );
    }
    add(
        [x + 4., y + height - 26., width - 8., 22.],
        "Done",
        true,
        Action::SettingsDone,
    );
}

/// The Back button across the top of a subcategory's panel.
fn options_back_button(add: &mut Add<'_>, w: f32, h: f32) {
    let [x, y, width, _] = options_panel(w, h);
    add(
        [x + 4., y + 4., width - 8., 18.],
        "< Back",
        true,
        Action::SettingsDone,
    );
}

fn options_panel_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    if !matches!(gui.screen, Screen::Options) {
        options_back_button(add, w, h);
    }
    let [x, y, width, _] = options_panel(w, h);
    let rows = options_rows(gui);
    let visible = options_visible_rows(h);
    let start = gui.options_scroll.min(rows.len().saturating_sub(visible));
    #[cfg(debug_assertions)]
    let shaders_busy = gui.screen.is_shaders() && gui.debug_shaders.busy();
    #[cfg(not(debug_assertions))]
    let shaders_busy = false;
    for (row, (label, action)) in rows.iter().skip(start).take(visible).enumerate() {
        let enabled = !matches!(action, Action::ClearAppearanceCache if gui.appearance_cache_busy)
            && !shaders_busy;
        add(
            [x + 6., y + 30. + row as f32 * 24., width - 12., 20.],
            label,
            enabled,
            *action,
        );
    }
}

fn touch_layout_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    // Below the controls, clear of Jump, Mine and the stick.
    add(
        [w / 2. - 110., h - 26., 100., 20.],
        "Reset",
        true,
        Action::TouchLayoutReset,
    );
    add(
        [w / 2. + 10., h - 26., 100., 20.],
        "Done",
        true,
        Action::TouchLayoutDone,
    );
}

fn settings_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let screen = gui.screen;
    let x = w / 2. - 100.;
    let settings: &[crate::settings::Setting] = match screen {
        Screen::Options => &crate::settings::Setting::GENERAL,
        Screen::VideoSettings => &crate::settings::Setting::VIDEO,
        Screen::OxideSettings => &crate::settings::Setting::OXIDE,
        Screen::MultiplayerSettings => &crate::settings::Setting::MULTIPLAYER,
        _ => &crate::settings::Setting::PERFORMANCE,
    };
    let top = match screen {
        Screen::VideoSettings => h / 6. - 14.,
        Screen::Performance => performance_grid_top(h),
        _ => h / 6.,
    };
    for (i, setting) in settings.iter().enumerate() {
        // Performance... takes the second slider row's right cell, under
        // Playermodel FOV.
        if screen == Screen::VideoSettings && i == 3 {
            add(
                [w / 2. + 5., top + 24., 150., 20.],
                "Performance...",
                true,
                Action::Performance,
            );
        }
        let index = match screen {
            Screen::VideoSettings if i >= 3 => i + 1,
            // Oxide Settings: Logo beside its editor, the mod menus, F3 Watermark
            // beside Credits, then the pet beside its age.
            Screen::OxideSettings if i == 1 => 4,
            Screen::OxideSettings if i >= 2 => i + 4,
            _ => i,
        };
        let label = gui.options.label(*setting);
        let column = index % 2;
        let row = (index / 2) as f32;
        let (center, top) = if *setting == Setting::Sensitivity {
            // GuiOptions.initGui: integer division for the slider's origin.
            ((w / 2.).floor(), top.floor())
        } else {
            (w / 2., top)
        };
        add(
            [
                center - 155. + column as f32 * 160.,
                top + row * 24.,
                150.,
                20.,
            ],
            &label,
            true,
            if *setting == crate::settings::Setting::SmoothLighting {
                Action::ToggleSmoothLighting
            } else {
                Action::Change(*setting)
            },
        );
    }
    if screen == Screen::Performance {
        let setting = crate::settings::Setting::GraphicsQuality;
        add(
            [w / 2. - 155., performance_slider_y(h), 310., 20.],
            &gui.options.label(setting),
            true,
            Action::Change(setting),
        );
    }
    let mut done_y = h - 40.;
    if screen == Screen::Options {
        add(
            [w / 2. - 155., h / 6. + 96., 150., 20.],
            "Video Settings...",
            true,
            Action::VideoSettings,
        );
        add(
            [w / 2. + 5., h / 6. + 96., 150., 20.],
            "Oxide Settings...",
            true,
            Action::OxideSettings,
        );
        add(
            [w / 2. - 155., h / 6. + 120., 150., 20.],
            "Controls...",
            true,
            Action::Controls,
        );
        add(
            [w / 2. + 5., h / 6. + 120., 150., 20.],
            "Multiplayer Settings...",
            true,
            Action::MultiplayerSettings,
        );
    } else if screen == Screen::VideoSettings {
        // The row above Done: the debug-only button on the left, the
        // renderer notices on the right.
        let next_row = top + (settings.len() + 1).div_ceil(2) as f32 * 24.;
        #[cfg(debug_assertions)]
        add(
            [w / 2. - 155., next_row, 150., 20.],
            "Shaders...",
            true,
            Action::Shaders,
        );
        done_y = done_y.max(next_row + 24.);
    }
    if screen == Screen::OxideSettings {
        add(
            [w / 2. + 5., h / 6., 150., 20.],
            "Edit 3D Logo Text...",
            true,
            Action::EditLogoText,
        );
    }
    if screen == Screen::MultiplayerSettings {
        let setting = crate::settings::Setting::DisableOsmCosmetics;
        add(
            [w / 2. + 5., top + 136., 150., 20.],
            &gui.options.label(setting),
            true,
            Action::Change(setting),
        );
        add(
            [w / 2. - 155., top + 136., 150., 20.],
            if gui.appearance_cache_busy {
                "Clearing Cache..."
            } else {
                "Clear Skin/Cloak Cache"
            },
            !gui.appearance_cache_busy,
            Action::ClearAppearanceCache,
        );
        done_y = h - 22.;
    }
    if screen == Screen::OxideSettings {
        add(
            [w / 2. - 155., h / 6. + 24., 150., 20.],
            "Minimap Settings...",
            true,
            Action::MinimapSettings,
        );
        add(
            [w / 2. + 5., h / 6. + 24., 150., 20.],
            "HowManyItems...",
            true,
            Action::ItemsSettings,
        );
        add(
            [w / 2. + 5., h / 6. + 48., 150., 20.],
            "Credits...",
            true,
            Action::Credits,
        );
        add(
            [w / 2. - 155., h / 6. + 96., 150., 20.],
            "Pet Name...",
            true,
            Action::EditPetName,
        );
    }
    add(
        match screen {
            Screen::Performance => [x, performance_slider_y(h) + 24., 200., 20.],
            Screen::Options => [x, (h / 6.).floor() + 168., 200., 20.],
            _ => [x, done_y, 200., 20.],
        },
        "Done",
        true,
        Action::SettingsDone,
    );
}

fn waypoints_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    for (row, _) in gui
        .waypoint_rows
        .iter()
        .skip(gui.waypoint_page * 5)
        .take(5)
        .enumerate()
    {
        add(
            [w / 2. + 78., 42. + row as f32 * 23., 64., 20.],
            "Delete",
            true,
            Action::DeleteWaypoint(gui.waypoint_page * 5 + row),
        );
    }
    add(
        [x, h - 68., 48., 20.],
        "<",
        gui.waypoint_page > 0,
        Action::WaypointPage(false),
    );
    add(
        [x + 52., h - 68., 96., 20.],
        "Add...",
        true,
        Action::AddWaypoint,
    );
    add(
        [x + 152., h - 68., 48., 20.],
        ">",
        (gui.waypoint_page + 1) * 5 < gui.waypoint_rows.len(),
        Action::WaypointPage(true),
    );
    add([x, h - 40., 200., 20.], "Done", true, Action::SettingsDone);
}

fn add_waypoint_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    add(
        [x, h - 52., 98., 20.],
        "Add",
        !gui.input.trim().is_empty(),
        Action::SaveWaypoint,
    );
    add(
        [x + 102., h - 52., 98., 20.],
        "Cancel",
        true,
        Action::CancelWaypoint,
    );
}

fn controls_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    for (row, index) in CONTROL_ORDER.into_iter().enumerate() {
        let key = key_name(gui.options.bindings[index]);
        let text = if gui.pending_binding == Some(index) {
            format!("> {key} <")
        } else {
            key
        };
        add(control_rect(row, w, h), &text, true, Action::Rebind(index));
    }
    add(
        [(w / 2.).floor() - 100., (h / 6.).floor() + 168., 200., 20.],
        "Done",
        true,
        Action::SettingsDone,
    );
}

/// GuiOptionsHMI's switch labels, in its order.
pub(super) fn item_option_labels(items: &crate::item_browser::Config) -> [String; 6] {
    let on = |b: bool| if b { "ON" } else { "OFF" };
    [
        format!(
            "Mode: {}",
            if items.cheats {
                "Cheat Mode"
            } else {
                "Recipe Mode"
            }
        ),
        format!("Item IDs: {}", on(items.item_ids)),
        format!("Centred Search Bar: {}", on(items.centred_search)),
        format!("Fast Search: {}", on(items.fast_search)),
        format!("Hide Items Mode: {}", on(items.hide_mode)),
        format!("Flip Scroll Direction: {}", on(items.scroll_inverted)),
    ]
}

/// GuiOptionsHMI.initGui: six GuiSmallButtons, then three below.
fn item_options_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let (left, top) = ((w / 2.).floor() - 155., (h / 6.).floor());
    for (i, label) in item_option_labels(&gui.items).iter().enumerate() {
        let rect = [
            left + (i % 2) as f32 * 160.,
            top + (i / 2) as f32 * 24.,
            150.,
            20.,
        ];
        add(rect, label, true, Action::ItemsToggle(i as u8));
    }
    let x = (w / 2.).floor() - 100.;
    add(
        [x, top + 108., 200., 20.],
        "Keybinds...",
        true,
        Action::ItemsControls,
    );
    add(
        [x, top + 132., 200., 20.],
        "Recipe Viewer Settings...",
        true,
        Action::ItemsTabs,
    );
    add([x, top + 168., 200., 20.], "Done", true, Action::ItemsDone);
}

/// GuiControlsHMI.initGui: 70-wide key buttons, two to a row, as GuiControls has them.
fn item_controls_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    for i in 0..crate::item_browser::KEYS.len() {
        let key = crate::key_names::name(gui.items.keys[i]);
        let label = if gui.item_binding == Some(i) {
            format!("> {key} <")
        } else {
            key.to_owned()
        };
        add(control_rect(i, w, h), &label, true, Action::ItemsRebind(i));
    }
    add(
        [(w / 2.).floor() - 100., (h / 6.).floor() + 168., 200., 20.],
        "Done",
        true,
        Action::ItemsDone,
    );
}

/// GuiTabOrder: each row's up and down arrows and its switch, then the size and Done.
fn item_tabs_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let left = (w / 2.).floor() - 155.;
    let last = gui.item_tabs.len() - 1;
    for (i, (tab, on)) in gui.item_tabs.iter().enumerate() {
        let y = 36. + i as f32 * 21.;
        add(
            [left, y, 20., 20.],
            "",
            *on && i > 0,
            Action::ItemsTabMove(i, false),
        );
        add(
            [left + 21., y, 20., 20.],
            "",
            *on && i < last,
            Action::ItemsTabMove(i, true),
        );
        let label = format!(
            "HowManyItems - {}: {}",
            tab.name(),
            if *on { "Enabled" } else { "Disabled" }
        );
        add(
            [left + 42., y, 268., 20.],
            &label,
            true,
            Action::ItemsTabToggle(i),
        );
    }
    let size = if gui.items.draggable_viewer {
        "Gui Size: Draggable"
    } else {
        "Gui Size: Auto"
    };
    let y = h - 39.;
    add(
        [(w / 2.).floor() - 154., y, 150., 20.],
        size,
        true,
        Action::ItemsViewerSize,
    );
    add(
        [(w / 2.).floor() + 4., y, 150., 20.],
        "Done",
        true,
        Action::ItemsDone,
    );
}

fn world_list_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let (middle, chosen) = ((w / 2.).floor(), gui.selected.is_some());
    add(
        [middle - 154., h - 52., 150., 20.],
        "Play Selected World",
        chosen,
        Action::PlayWorld,
    );
    add(
        [middle - 154., h - 28., 70., 20.],
        "Rename",
        chosen,
        Action::RenameWorld,
    );
    add(
        [middle - 74., h - 28., 70., 20.],
        "Delete",
        chosen,
        Action::DeleteWorld,
    );
    add(
        [middle + 4., h - 52., 150., 20.],
        "Create New World",
        true,
        Action::CreateWorld,
    );
    add(
        [middle + 4., h - 28., 72., 20.],
        if gui.importing_world {
            "Importing..."
        } else {
            "Import..."
        },
        !gui.importing_world,
        Action::ImportWorld,
    );
    add(
        [middle + 82., h - 28., 72., 20.],
        "Cancel",
        true,
        Action::Main,
    );
}

fn texture_packs_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let middle = (w / 2.).floor();
    add(
        [middle - 154., h - 48., 150., 20.],
        "Open texture pack folder",
        true,
        Action::OpenPackFolder,
    );
    add(
        [middle + 4., h - 48., 150., 20.],
        "Done",
        true,
        Action::PackDone,
    );
}

/// Nothing here leads into the game: only a texture pack (or the download) lets it continue.
fn missing_textures_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let (x, y) = (w / 2. - 100., (h / 4.).floor() + 90.);
    // Taller than the rest: two lines of colored text (`draw_two_line_button`).
    add(
        [x, y, 200., 30.],
        "Use Legacypack\nby nSpace",
        true,
        Action::UseLegacyPack,
    );
    add(
        [x, y + 34., 98., 20.],
        "Open folder",
        true,
        Action::OpenPackFolder,
    );
    add(
        [x + 102., y + 34., 98., 20.],
        "Try again",
        true,
        Action::RetryTextures,
    );
    add([x, y + 58., 200., 20.], "Quit game", true, Action::Quit);
}

fn world_form_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let screen = gui.screen;
    let (left, top) = ((w / 2.).floor() - 100., (h / 4.).floor());
    if screen == Screen::CreateWorld {
        add(
            [left, top + 108., 200., 20.],
            "Create New World",
            !gui.world_name.is_empty(),
            Action::CreateConfirm,
        );
    } else {
        add(
            [left, top + 108., 200., 20.],
            "Rename",
            !gui.world_name.trim().is_empty(),
            Action::RenameConfirm,
        );
    }
    add(
        [left, top + 132., 200., 20.],
        "Cancel",
        true,
        Action::Singleplayer,
    );
}

fn delete_world_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let (left, top) = ((w / 2.).floor() - 155., (h / 6.).floor() + 96.);
    add(
        [left, top, 150., 20.],
        "Delete",
        true,
        Action::DeleteConfirm,
    );
    add(
        [left + 160., top, 150., 20.],
        "Cancel",
        true,
        Action::Singleplayer,
    );
}

fn statistics_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let middle = (w / 2.).floor();
    add(
        [middle + 4., h - 28., 150., 20.],
        "Done",
        true,
        Action::Pause,
    );
    add(
        [middle - 154., h - 52., 100., 20.],
        "General",
        true,
        Action::StatsTab(0),
    );
    add(
        [middle - 46., h - 52., 100., 20.],
        "Blocks",
        !gui.stats.blocks.is_empty(),
        Action::StatsTab(1),
    );
    add(
        [middle + 62., h - 52., 100., 20.],
        "Items",
        !gui.stats.items.is_empty(),
        Action::StatsTab(2),
    );
}

fn minimap_buttons(
    gui: &Gui,
    add: &mut Add<'_>,
    w: f32,
    h: f32,
    settings: &[crate::settings::Setting],
) {
    let screen = gui.screen;
    use crate::settings::Setting;
    let hub = screen == Screen::MinimapSettings;
    let row = minimap_row_height(screen);
    let [x, y, width, _] = minimap_panel(w, h, settings, screen);
    let mut y = y + 22.;
    if screen == Screen::MinimapControls {
        for i in crate::settings::MINIMAP_BINDINGS {
            let key = key_name(gui.options.bindings[i]);
            let key = if gui.pending_binding == Some(i) {
                format!("> {key} <")
            } else {
                key
            };
            let label = format!("{}: {key}", crate::settings::CONTROLS[i].0);
            add(
                [x + 10., y, width - 20., row - 1.],
                &label,
                true,
                Action::Rebind(i),
            );
            y += row;
        }
    }
    let radar = gui.minimap_access.is_none_or(|access| access.radar());
    for &setting in settings {
        let height = minimap_setting_row(screen, setting);
        let enabled = match setting {
            Setting::MapCave => gui.minimap_access.is_none_or(|access| access.cave()),
            Setting::MapRadar => radar,
            _ => setting.radar_category().is_none_or(|(flag, _)| {
                gui.minimap_access
                    .is_none_or(|access| access.radar_category(flag))
            }),
        };
        let label = if setting == Setting::MapCave && !enabled {
            "Map layer: Surface only".into()
        } else {
            gui.options.label(setting)
        };
        let left = x + 10.;
        let arrow_width = 18.;
        let control_width = width - 20.;
        let label_width = if setting.is_player_marker() {
            control_width - 2. * (arrow_width + 1.)
        } else {
            control_width
        };
        add(
            [left, y, label_width, height - 1.],
            &label,
            enabled,
            Action::Change(setting),
        );
        if setting.is_player_marker() {
            let previous = left + label_width + 1.;
            add(
                [previous, y, arrow_width, height - 1.],
                "<",
                enabled,
                Action::PreviousPlayerMarker(setting),
            );
            add(
                [previous + arrow_width + 1., y, arrow_width, height - 1.],
                ">",
                enabled,
                Action::Change(setting),
            );
        }
        y += height;
    }
    if hub {
        for (label, action) in MINIMAP_DESTINATIONS {
            add(
                [x + 10., y, width - 20., row - 1.],
                label,
                action != Action::MinimapRadar || radar,
                action,
            );
            y += row;
        }
        let button_width = (width - 24.) / 2.;
        add(
            [x + 10., y + 4., button_width, 15.],
            "Waypoints",
            gui.shows_world(),
            Action::Waypoints,
        );
        add(
            [x + 14. + button_width, y + 4., button_width, 15.],
            "Done",
            true,
            Action::SettingsDone,
        );
    } else {
        add(
            [x + width - 68., y + 4., 58., 15.],
            "Back",
            true,
            Action::SettingsDone,
        );
    }
}
