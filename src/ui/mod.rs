//! Title, counter, pause menu and victory panel.

pub mod text;

use crate::{
    collectibles::{BallFound, Progress},
    core::{GameState, RestartWorld},
    debug::Options,
    rendering::textures,
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button, observe},
    window::PrimaryWindow,
};

const CREAM: Color = Color::srgb(1.0, 0.975, 0.915);
const INK: Color = Color::srgb(0.20, 0.16, 0.13);
const GLASS: Color = Color::srgba(0.13, 0.16, 0.10, 0.52);
const BUTTON: Color = Color::srgb(0.80, 0.24, 0.16);
const BUTTON_HOVER: Color = Color::srgb(0.90, 0.34, 0.22);

#[derive(Component)]
struct CounterText;

#[derive(Component)]
struct BallIcon {
    kick: f32,
}

#[derive(Component)]
struct Praise {
    age: f32,
}

/// Opening title and control hints, which fade away by themselves.
#[derive(Component)]
struct Fades {
    from: f32,
    length: f32,
    alpha: f32,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn_hud)
            .add_systems(
                Update,
                (pause_keys, count, celebrate_ball, fade, hover_buttons),
            )
            .add_systems(PostUpdate, fade_shadows)
            .add_systems(OnEnter(GameState::Paused), (freeze, pause_menu))
            .add_systems(OnExit(GameState::Paused), thaw)
            .add_systems(OnEnter(GameState::Victory), victory_menu);
    }
}

/// Rounded and friendly, using what each computer already has.
fn font(size: f32) -> TextFont {
    TextFont::from(FontSource::families(
        "'Arial Rounded MT Bold', ui-rounded, 'Segoe UI Black', 'Segoe UI', sans-serif",
    ))
    .with_font_size(FontSize::Px(size))
}

const SHADOW: f32 = 0.45;

/// Shadows do not follow the text's transparency by themselves.
fn fade_shadows(mut texts: Query<(&TextColor, &mut TextShadow), Changed<TextColor>>) {
    for (color, mut shadow) in &mut texts {
        shadow.color.set_alpha(color.0.alpha() * SHADOW);
    }
}

fn soft_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(2.0),
        color: Color::srgba(0.0, 0.0, 0.0, SHADOW),
    }
}

fn spawn_hud(mut commands: Commands, mut images: ResMut<Assets<Image>>, options: Res<Options>) {
    let icon = images.add(textures::tennis_ball_icon());
    commands.spawn((
        Name::new("Counter"),
        Node {
            position_type: PositionType::Absolute,
            top: px(22),
            left: px(22),
            padding: UiRect::axes(px(16), px(9)),
            column_gap: px(13),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(GLASS),
        children![
            (
                BallIcon { kick: 0.0 },
                ImageNode::new(icon),
                Node {
                    width: px(44),
                    height: px(44),
                    ..default()
                },
            ),
            (
                CounterText,
                Text::new(""),
                font(30.0),
                TextColor(CREAM),
                Node {
                    margin: UiRect::right(px(8)),
                    ..default()
                },
            ),
        ],
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: percent(17),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Praise { age: 10.0 },
            Text::new(""),
            font(30.0),
            TextColor(CREAM.with_alpha(0.0)),
            soft_shadow(),
        )],
    ));
    if options.automated() {
        return;
    }
    let line = |t: &str, size: f32, from: f32, length: f32, alpha: f32| {
        (
            Text::new(t),
            font(size),
            TextColor(CREAM.with_alpha(0.0)),
            soft_shadow(),
            TextLayout::justify(Justify::Center),
            Fades {
                from,
                length,
                alpha,
            },
        )
    };
    commands.spawn((
        Name::new("Title"),
        Node {
            position_type: PositionType::Absolute,
            top: percent(13),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            ..default()
        },
        children![
            line(text::TITLE, 74.0, 0.4, 5.6, 1.0),
            line(text::SUBTITLE, 28.0, 1.0, 5.0, 1.0),
        ],
    ));
    commands.spawn((
        Name::new("Hints"),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(26),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(8),
            ..default()
        },
        children![
            line(
                &format!("{}: {}", text::WORLD, text::OBJECTIVE),
                25.0,
                2.0,
                12.0,
                1.0
            ),
            line(text::CONTROLS, 18.0, 2.6, 14.0, 0.85),
        ],
    ));
}

fn fade(
    time: Res<Time>,
    mut commands: Commands,
    mut texts: Query<(Entity, &Fades, &mut TextColor)>,
) {
    let now = time.elapsed_secs();
    for (e, f, mut color) in &mut texts {
        let t = now - f.from;
        if t > f.length {
            commands.entity(e).remove::<Fades>();
        }
        let a = (t / 0.8).min((f.length - t) / 1.2).clamp(0.0, 1.0);
        color.0.set_alpha(a * f.alpha);
    }
}

fn count(
    time: Res<Time<Real>>,
    progress: Res<Progress>,
    mut text: Single<&mut Text, With<CounterText>>,
    icon: Single<(&mut BallIcon, &mut UiTransform)>,
    mut found: MessageReader<BallFound>,
) {
    if progress.is_changed() {
        let line = format!("{} / {}", progress.count(), progress.total());
        if text.0 != line {
            text.0 = line;
        }
    }
    let (mut icon, mut transform) = icon.into_inner();
    if found.read().count() > 0 {
        icon.kick = 1.0;
    }
    if icon.kick > 0.0 {
        icon.kick = (icon.kick - time.delta_secs() * 1.8).max(0.0);
        let k = icon.kick;
        transform.scale = Vec2::splat(1.0 + 0.55 * k * (k * 9.0).sin().abs());
        transform.rotation =
            Rot2::radians((1.0 - k) * std::f32::consts::TAU * (k > 0.0) as i32 as f32);
    }
}

fn celebrate_ball(
    time: Res<Time<Real>>,
    progress: Res<Progress>,
    mut found: MessageReader<BallFound>,
    mut restarts: MessageReader<RestartWorld>,
    praise: Single<(&mut Praise, &mut Text, &mut TextColor)>,
) {
    let (mut p, mut t, mut color) = praise.into_inner();
    if found.read().count() > 0 {
        t.0 = text::praise(progress.count(), progress.total());
        p.age = 0.0;
    }
    if restarts.read().count() > 0 {
        p.age = 2.6;
    }
    if p.age < 3.0 {
        p.age += time.delta_secs();
        color
            .0
            .set_alpha((p.age * 7.0).min((2.6 - p.age) * 2.0).clamp(0.0, 1.0));
    }
}

fn pause_keys(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    state: Res<State<GameState>>,
    options: Res<Options>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut had_focus: Local<bool>,
    mut next: ResMut<NextState<GameState>>,
    mut restarts: MessageWriter<RestartWorld>,
) {
    let pressed = keys.just_pressed(KeyCode::Escape)
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::Start));
    // Switching to another program pauses the game.
    let left = *had_focus && !window.focused && !options.automated();
    *had_focus = window.focused;
    match state.get() {
        GameState::Playing if pressed || left => next.set(GameState::Paused),
        GameState::Paused if pressed => next.set(GameState::Playing),
        GameState::Victory if pressed => next.set(GameState::Playing),
        GameState::Victory
            if keys.just_pressed(KeyCode::Enter)
                || gamepads
                    .iter()
                    .any(|g| g.just_pressed(GamepadButton::South)) =>
        {
            restarts.write(RestartWorld);
        }
        _ => {}
    }
}

fn freeze(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn thaw(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

fn button(label: &str) -> impl Bundle + use<> {
    (
        Button,
        Hovered::default(),
        Node {
            width: px(270),
            height: px(56),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(BUTTON),
        children![(Text::new(label), font(23.0), TextColor(CREAM))],
    )
}

fn hover_buttons(
    mut buttons: Query<(&Hovered, &mut BackgroundColor), (With<Button>, Changed<Hovered>)>,
) {
    for (h, mut c) in &mut buttons {
        c.0 = if h.get() { BUTTON_HOVER } else { BUTTON };
    }
}

fn panel_root(state: GameState, shade: f32) -> impl Bundle {
    (
        DespawnOnExit(state),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.06, 0.08, 0.04, shade)),
    )
}

fn panel() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14),
            padding: UiRect::axes(px(54), px(36)),
            border_radius: BorderRadius::all(px(34)),
            ..default()
        },
        BackgroundColor(CREAM.with_alpha(0.94)),
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.35),
            px(0),
            px(12),
            px(0),
            px(34),
        ),
    )
}

fn heading(t: &str, size: f32) -> impl Bundle + use<> {
    (
        Text::new(t),
        font(size),
        TextColor(INK),
        Node {
            margin: UiRect::bottom(px(8)),
            ..default()
        },
    )
}

fn pause_menu(mut commands: Commands) {
    commands
        .spawn(panel_root(GameState::Paused, 0.38))
        .with_children(|root| {
            root.spawn(panel()).with_children(|p| {
                p.spawn(heading(text::PAUSED, 38.0));
                p.spawn((
                    button(text::RESUME),
                    observe(|_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                        next.set(GameState::Playing);
                    }),
                ));
                p.spawn((
                    button(text::RESTART),
                    observe(|_: On<Activate>, mut r: MessageWriter<RestartWorld>| {
                        r.write(RestartWorld);
                    }),
                ));
                p.spawn((
                    button(text::QUIT),
                    observe(|_: On<Activate>, mut exit: MessageWriter<AppExit>| {
                        exit.write(AppExit::Success);
                    }),
                ));
            });
        });
}

fn victory_menu(mut commands: Commands, progress: Res<Progress>) {
    let line = text::victory_line(progress.total(), progress.seconds);
    commands
        .spawn((
            panel_root(GameState::Victory, 0.0),
            // Low on the screen, so the champion stays visible.
        ))
        .insert(Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            padding: UiRect::bottom(px(36)),
            ..default()
        })
        .with_children(|root| {
            root.spawn(panel()).with_children(|p| {
                p.spawn(heading(text::VICTORY, 46.0));
                p.spawn(heading(&line, 23.0));
                p.spawn(Node {
                    column_gap: px(16),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        button(text::PLAY_AGAIN),
                        observe(|_: On<Activate>, mut r: MessageWriter<RestartWorld>| {
                            r.write(RestartWorld);
                        }),
                    ));
                    row.spawn((
                        button(text::KEEP_EXPLORING),
                        observe(|_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                            next.set(GameState::Playing);
                        }),
                    ));
                });
            });
        });
}
