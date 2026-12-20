#![feature(deref_patterns)]

mod camera;
mod graph;
pub mod parser;
mod pattern;
mod utils;

use crate::camera::{CameraPlugin, PanOrbitCamera, PanOrbitCameraSettings};
use crate::graph::CrochetGraph;
use crate::graph::EdgeWithNodes;
use bevy::color;
use bevy::dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin, InfiniteGridSettings};
use bevy::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;

#[derive(Message)]
struct SetPatternStringEvent(String);

#[derive(Debug, Clone)]
pub struct ReactEvent {
    kind: ReactEventKind,
    payload: String,
}

#[wasm_bindgen]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ReactEventKind {
    SetPattern = "SetPattern",
}

static REACT_EVENT_QUEUE: std::sync::Mutex<Vec<ReactEvent>> = std::sync::Mutex::new(Vec::new());

#[wasm_bindgen]
pub fn send_to_bevy(kind: ReactEventKind, payload: String) {
    if let Ok(mut queue) = REACT_EVENT_QUEUE.lock() {
        queue.push(ReactEvent { kind, payload });
    }
}

fn process_react_events(mut set_pattern_event: MessageWriter<SetPatternStringEvent>) {
    if let Ok(mut queue) = REACT_EVENT_QUEUE.lock() {
        for event in queue.drain(..) {
            match event.kind {
                ReactEventKind::SetPattern => {
                    set_pattern_event.write(SetPatternStringEvent(event.payload));
                }
                ReactEventKind::__Invalid => {
                    error!("Unexpected react event: {}", event.payload);
                }
            }
        }
    }
}

fn on_set_pattern_string(
    mut events: MessageReader<SetPatternStringEvent>,
    mut graph: ResMut<CrochetGraph>,
) {
    if let Some(SetPatternStringEvent(value)) = events.read().last() {
        /*if let Ok((_, pattern)) = parse_pattern(value) {
            *graph = CrochetGraph::from(&pattern);
        } else {
            info!("Invalid pattern");
        }*/
    }
}

#[wasm_bindgen::prelude::wasm_bindgen]
pub fn run_bevy(canvas_selector: String) {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Crochet".to_string(),
                    canvas: Some(canvas_selector),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            }),
            InfiniteGridPlugin,
        ))
        .add_message::<SetPatternStringEvent>()
        .insert_resource(CrochetGraph::new())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                (process_react_events, on_set_pattern_string).chain(),
                (update_graph, giz).chain(),
            ),
        )
        .add_plugins(CameraPlugin)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            near: 0.001,
            far: 10.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 0.1, 0.1).looking_at(Vec3::ZERO, Vec3::Y),
        PanOrbitCamera::default(),
        PanOrbitCameraSettings::default(),
    ));

    commands.spawn((
        InfiniteGrid,
        InfiniteGridSettings {
            fadeout_distance: 10.0,
            scale: 10.0,
            ..default()
        },
    ));
}

fn update_graph(mut graph: ResMut<CrochetGraph>, time: Res<Time>) {
    graph.update(time.delta_secs());
}

fn giz(mut gizmos: Gizmos, graph: Res<CrochetGraph>) {
    for EdgeWithNodes { edge, from, to } in graph.edges_with_nodes() {
        gizmos.arrow(
            from.pos(),
            to.pos(),
            if edge.is_main() {
                color::palettes::tailwind::RED_500
            } else {
                color::palettes::tailwind::BLUE_500
            },
        );
    }
}
