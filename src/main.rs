
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const BACKGROUND: Color = Color::from_hex(0x101114);
const SIDEBAR: Color = Color::from_hex(0x191B20);
const PANEL: Color = Color::from_hex(0x20232A);

const TEXT: Color = Color::from_hex(0xE5E5E5);
const TEXT_MUTED: Color = Color::from_hex(0x858B96);

const ACCENT: Color = Color::from_hex(0x65B9D2);
const ACCENT_HOVER: Color = Color::from_hex(0x82CBE0);

const BORDER: Color = Color::from_hex(0x30343C);
const PARTICLE: Color = Color::from_hex(0xE1E5E5);

const SIDEBAR_RATIO: f32 = 0.23;
const SIDEBAR_MIN: f32 = 260.0;
const SIDEBAR_MAX: f32 = 360.0;

struct Particle {
    x: f32,
    y: f32
}

struct Rect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Rect {
    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x
            && x <= self.x + self.width
            && y >= self.y
            && y <= self.y + self.height
    }
}

// =========================
// UI: BASIC ELEMENTS
// =========================

fn draw_panel(rect: &Rect, color: Color) {
    draw_rectangle(
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        color,
    );
}

fn draw_separator(x: f32, y: f32, width: f32) {
    draw_line(
        x,
        y,
        x + width,
        y,
        1.0,
        BORDER,
    );
}

fn draw_label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(text, x, y, size, color);
}

// =========================
// UI: BUTTON
// =========================

fn draw_button(text: &str, rect: &Rect) -> bool {
    let (mouse_x, mouse_y) = mouse_position();

    let hovered = rect.contains(mouse_x, mouse_y);

    let color = if hovered {
        Color::from_hex(0x343B48)
    } else {
        PANEL
    };

    draw_panel(&rect, color);

    draw_text(
        text,
        rect.x + 12.0,
        rect.y + rect.height / 2.0 + 5.0,
        15.0,
        TEXT,
    );

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

// =========================
// UI: CHECKBOX
// =========================

fn draw_checkbox(
    text: &str,
    rect: Rect,
    value: &mut bool,
) {
    let (mouse_x, mouse_y) = mouse_position();

    let hovered = rect.contains(mouse_x, mouse_y);

    if hovered && is_mouse_button_pressed(MouseButton::Left) {
        *value = !*value;
    }

    let box_size = 18.0;

    let box_x = rect.x;
    let box_y = rect.y + (rect.height - box_size) / 2.0;

    draw_rectangle(
        box_x,
        box_y,
        box_size,
        box_size,
        if hovered {
            ACCENT_HOVER
        } else {
            BORDER
        },
    );

    if *value {
        draw_rectangle(
            box_x + 3.0,
            box_y + 3.0,
            box_size - 6.0,
            box_size - 6.0,
            ACCENT,
        );
    } else {
        draw_rectangle(
            box_x + 2.0,
            box_y + 2.0,
            box_size - 4.0,
            box_size - 4.0,
            PANEL,
        );
    }

    draw_text(
        text,
        box_x + box_size + 12.0,
        rect.y + rect.height / 2.0 + 5.0,
        16.0,
        TEXT,
    );
}

// =========================
// UI: SLIDER
// =========================

fn draw_slider(
    label: &str,
    value_text: &str,
    rect: Rect,
    value: &mut f32,
    min: f32,
    max: f32,
    active: &mut bool,
) {
    let (mouse_x, mouse_y) = mouse_position();

    let track_height = 6.0;

    let track = Rect {
        x: rect.x,
        y: rect.y + 27.0,
        width: rect.width,
        height: track_height,
    };

    let hovered = Rect {
        x: track.x,
        y: track.y - 10.0,
        width: track.width,
        height: track.height + 20.0,
    }
    .contains(mouse_x, mouse_y);

    if hovered && is_mouse_button_pressed(MouseButton::Left) {
        *active = true;
    }

    if *active && is_mouse_button_down(MouseButton::Left) {
        let position = ((mouse_x - track.x) / track.width)
            .clamp(0.0, 1.0);

        *value = min + position * (max - min);
    }

    if !is_mouse_button_down(MouseButton::Left) {
        *active = false;
    }

    let progress = ((*value - min) / (max - min))
        .clamp(0.0, 1.0);

    draw_text(
        label,
        rect.x,
        rect.y + 12.0,
        15.0,
        TEXT,
    );

    let value_size = measure_text(
        value_text,
        None,
        15,
        1.0,
    );

    draw_text(
        value_text,
        rect.x + rect.width - value_size.width,
        rect.y + 12.0,
        15.0,
        TEXT_MUTED,
    );

    draw_rectangle(
        track.x,
        track.y,
        track.width,
        track.height,
        BORDER,
    );

    draw_rectangle(
        track.x,
        track.y,
        track.width * progress,
        track.height,
        ACCENT,
    );

    let handle_x = track.x + track.width * progress;

    draw_circle(
        handle_x,
        track.y + track.height / 2.0,
        7.0,
        if *active {
            ACCENT_HOVER
        } else {
            ACCENT
        },
    );
}


// =========================
// DRAW PARTICLE
// =========================

fn draw_particles(
    particles: &Vec<Particle>,
    color: &Color
) {
    for particle in particles {
        draw_circle(
            particle.x,
            particle.y,
            3.0,
            *color
        );
    }
}

fn create_particles(
    area_width: f32,
    area_height: f32,
    start_x: f32,
    start_y: f32,
    count: usize,
    particles: &mut Vec<Particle>
) {
    while particles.len() < count {
        let x = gen_range(start_x, start_x + area_width);
        let y = gen_range(start_y, start_y + area_height);

        particles.push(Particle { x, y });
    }

    particles.truncate(count);
}

// =========================
// MAIN
// =========================

#[macroquad::main("Flow Field")]
async fn main() {
    let mut particle_count = 500.0;
    let mut particle_speed = 1.0;
    let mut show_trails = true;
    let mut particles:Vec<Particle> = Vec::new();

    let mut particle_slider_active = false;
    let mut speed_slider_active = false;

    loop {
        clear_background(BACKGROUND);

        let window_width = screen_width();
        let window_height = screen_height();

        let sidebar_width = (window_width * SIDEBAR_RATIO)
            .clamp(SIDEBAR_MIN, SIDEBAR_MAX)
            .min(window_width);

        let content_width = window_width - sidebar_width;

        let padding = 20.0;
        let element_width = sidebar_width - padding * 2.0;

        // =========================
        // MAIN CONTENT
        // =========================

        draw_panel(
            &Rect {
                x: sidebar_width,
                y: 0.0,
                width: content_width,
                height: window_height,
            },
            BACKGROUND,
        );

        draw_panel(
            &Rect {
                x: sidebar_width,
                y: 0.0,
                width: content_width,
                height: 56.0,
            },
            SIDEBAR,
        );

        draw_separator(
            sidebar_width,
            56.0,
            content_width,
        );

        draw_label(
            "FLOW FIELD / SIMULATOR",
            sidebar_width + padding,
            35.0,
            18.0,
            TEXT,
        );

        draw_label(
            "READY",
            window_width - 85.0,
            35.0,
            14.0,
            ACCENT,
        );

        // =========================
        // SIDEBAR
        // =========================

        draw_panel(
            &Rect {
                x: 0.0,
                y: 0.0,
                width: sidebar_width,
                height: window_height,
            },
            SIDEBAR,
        );

        draw_label(
            "FLOW FIELD",
            padding,
            35.0,
            20.0,
            TEXT,
        );

        draw_separator(
            padding,
            60.0,
            element_width,
        );

        draw_label(
            "SIMULATION",
            padding,
            90.0,
            13.0,
            TEXT_MUTED,
        );

        draw_slider(
            "Particles",
            &format!("{:.0}", particle_count),
            Rect {
                x: padding,
                y: 108.0,
                width: element_width,
                height: 42.0,
            },
            &mut particle_count,
            100.0,
            20000.0,
            &mut particle_slider_active,
        );


        draw_slider(
            "Particles",
            &format!("{:.0}", particle_count),
            Rect {
                x: padding,
                y: 108.0,
                width: element_width,
                height: 42.0,
            },
            &mut particle_count,
            100.0,
            20000.0,
            &mut particle_slider_active,
        );

        let width_area = window_width - sidebar_width;
        let height_area = window_height + 60.0;

        create_particles(
            width_area,
            height_area,
            sidebar_width,
            60.0,
            particle_count as usize,
            &mut particles
        );

        draw_particles(&particles, &PARTICLE);

        draw_slider(
            "Speed",
            &format!("{:.1}", particle_speed),
            Rect {
                x: padding,
                y: 166.0,
                width: element_width,
                height: 42.0,
            },
            &mut particle_speed,
            0.1,
            5.0,
            &mut speed_slider_active,
        );

        draw_checkbox(
            "Show trails",
            Rect {
                x: padding,
                y: 232.0,
                width: element_width,
                height: 24.0,
            },
            &mut show_trails,
        );

        draw_separator(
            padding,
            280.0,
            element_width,
        );

        if draw_button(
            "RESET SIMULATION",
            &Rect {
                x: padding,
                y: 305.0,
                width: element_width,
                height: 38.0,
            },
        ) {
            particle_count = 500.0;
            particle_speed = 1.0;
            show_trails = true;
        }

        // =========================
        // SIMULATION
        // =========================








        
        next_frame().await;
    }
}
