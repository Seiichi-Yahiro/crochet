use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use std::ops::Range;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (initialize_pan_orbit_camera, pan_orbit_camera).chain());
    }
}

#[derive(Debug, Component)]
pub struct PanOrbitCamera {
    pub target: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for PanOrbitCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            distance: 0.0,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

#[derive(Debug, Component)]
pub struct PanOrbitCameraSettings {
    pub orbit_speed: f32,
    pub pan_speed: f32,
    pub zoom_speed: f32,
    pub pitch_range: Range<f32>,
}

impl Default for PanOrbitCameraSettings {
    fn default() -> Self {
        let pitch_limit = FRAC_PI_2 - 0.01;

        Self {
            pitch_range: -pitch_limit..pitch_limit,
            orbit_speed: 0.003,
            pan_speed: 0.0003,
            zoom_speed: 0.03,
        }
    }
}

fn initialize_pan_orbit_camera(
    mut query: Query<
        (&Transform, &mut PanOrbitCamera),
        Added<PanOrbitCamera>,
    >,
) {
    for (transform, mut camera) in &mut query {
        let offset = transform.translation - camera.target;
        camera.distance = offset.length();

        let forward = transform.forward();

        camera.yaw = forward.x.atan2(-forward.z);
        camera.pitch = forward.y.asin();
    }
}

fn pan_orbit_camera(
    camera_query: Single<(&mut Transform, &mut PanOrbitCamera, &PanOrbitCameraSettings), With<Camera>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    let (mut transform, mut camera, settings) = camera_query.into_inner();

    let mouse_delta = mouse_motion.delta;

    if mouse_buttons.pressed(MouseButton::Right) {
        if keyboard_input.pressed(KeyCode::ShiftLeft) {
            // Pan
            let right = transform.right();
            let up = transform.up();

            camera.target -=
                right * mouse_delta.x * settings.pan_speed;

            camera.target +=
                up * mouse_delta.y * settings.pan_speed;
        } else {
            // Orbit
            let delta_pitch = -mouse_delta.y * settings.orbit_speed;
            let delta_yaw = -mouse_delta.x * settings.orbit_speed;

            camera.pitch = (camera.pitch + delta_pitch)
                .clamp(settings.pitch_range.start, settings.pitch_range.end);

            camera.yaw += delta_yaw;
        }
    }

    // Zoom
    let scroll = match mouse_scroll.unit {
        MouseScrollUnit::Line => mouse_scroll.delta.y,
        MouseScrollUnit::Pixel => mouse_scroll.delta.y * 0.01,
    };

    camera.distance *= (-scroll * settings.zoom_speed).exp();
    camera.distance = camera.distance.clamp(0.01, 1000.0);

    // Derive transform from camera state.
    transform.rotation = Quat::from_euler(
        EulerRot::YXZ,
        camera.yaw,
        camera.pitch,
        0.0,
    );

    transform.translation =
        camera.target - transform.forward() * camera.distance;
}
