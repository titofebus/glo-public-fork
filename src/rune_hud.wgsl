// The dictation HUD on every OS, drawn by `rune_hud.rs` through the HUD
// overlay's Rune compositor. The compact indicator uses the level and
// stage from Dot scope. Positions are in points from the window's middle, y down;
// colours are sRGB-encoded, premultiplied. `smoothstep` is spelled out
// (`sstep`) because `coverage` relies on descending edges, which WGSL leaves
// to the backend.
//
// The viewport is the HUD's window: the whole overlay, or the Sounds sheet's
// stage in the Settings window. `uv` runs across it and `position` is the
// pixel within it. A linear (sRGB-format) target gets the colours decoded.

override linear_target: bool = false;
override dots_only: bool = false;

struct Varyings {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn indicator_vertex(@builtin(vertex_index) vertex_id: u32) -> Varyings {
    var positions = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    let p = positions[vertex_id];
    return Varyings(vec4f(p, 0.0, 1.0), vec2f(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5));
}

fn sstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn rounded_box(point: vec2f, half_size: vec2f, radius: f32) -> f32 {
    let q = abs(point) - half_size + radius;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

// A shadow's falloff, 1 inside to 0 far out, over `width` pt. `tanh` of a
// large argument overflows `exp` on Metal, so the argument is clamped.
fn falloff(distance: f32, width: f32) -> f32 {
    return 0.5 - 0.5 * tanh(clamp(distance / width, -8.0, 8.0));
}

fn coverage(distance: f32, softness: f32) -> f32 {
    return sstep(softness, -softness, distance);
}

fn composite(destination: ptr<function, vec4f>, color: vec3f, alpha_in: f32) {
    let alpha = clamp(alpha_in, 0.0, 1.0);
    (*destination) = vec4f(
        color * alpha + (*destination).rgb * (1.0 - alpha),
        alpha + (*destination).a * (1.0 - alpha));
}

fn dithered(result_in: vec4f, position: vec2f) -> vec4f {
    var result = result_in;
    if (result.a > 0.0) {
        let pixel = floor(position);
        let n1 = fract(52.9829189 * fract(dot(pixel, vec2f(0.06711056, 0.00583715))));
        let n2 = fract(
            52.9829189 * fract(dot(pixel + vec2f(17.0, 31.0), vec2f(0.06711056, 0.00583715))));
        let dither = ((n1 - n2) / 255.0) * result.a;
        result = vec4f(clamp(result.rgb + vec3f(dither), vec3f(0.0), vec3f(result.a)), result.a);
    }
    return result;
}

// Premultiplied display colour as the target takes it.
fn for_target(result: vec4f) -> vec4f {
    if (!linear_target || result.a <= 0.0) {
        return result;
    }
    let c = result.rgb / result.a;
    let linear = select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
    return vec4f(linear * result.a, result.a);
}

// Each dot's (brightness, freshness) arrives as normalized u16s, row by row;
// the plate, glow, and dot shapes follow the t422 prototype's look A.
struct DotUniforms {
    resolution: vec2f,
    backing_scale: f32,
    width: f32,
    height: f32,
    opacity: f32,
    scale: f32,
    softness: f32,
    pitch: f32,
    columns: f32,
    rows: f32,
    glow: f32,
    grid: f32,
    live: f32,
    cool: f32,
    dark: f32,
    base: vec4f,
    core: vec4f,
    plate: vec4f,
    rim: vec4f,
    shadow: vec4f,
    // The plate's middle from the window's (pt, y down), its fit, and 1 in
    // an island.
    plate_layout: vec4f,
    // The island's half width, height, top edge, and bottom radius, pt.
    island: vec4f,
    // Field radius (notch half width for ears), layout flag (left anchor
    // or ears), the 0–1 voice level, and the floating Glass gate.
    field: vec4f,
    // Done and failed, 0 to 1, then the lattice's horizontal shift in
    // points and the stage clock, held at zero with Reduce Motion.
    ears: vec4f,
    // The Liquid Glass capsule's rim, top glint, a spare, and shadow, 0–1
    // (Labs › Liquid Glass HUD).
    glass: vec4f,
    // Hover Lock -> Submit's widened pill: the dots' own plate middle from the
    // pill's (pt) and its half width; zero when not widened.
    wing: vec4f,
}

// The island grown out of the notch: a box hanging from the screen's top
// edge, rounded below, with concave fillets where it meets the top edge.
fn island_distance(point: vec2f, island: vec4f) -> f32 {
    let half_width = island.x;
    let height = island.y;
    let top = island.z;
    let radius = max(island.w, 0.0);
    let fillet = clamp(height * 0.25, 0.0, 6.0);
    // Reaches `radius` above the top so only the lower corners round.
    let body_center = vec2f(0.0, top + (height - radius) * 0.5);
    let body = rounded_box(point - body_center, vec2f(half_width, (height + radius) * 0.5), radius);
    let q = vec2f(abs(point.x), point.y);
    let square_center = vec2f(half_width + fillet * 0.5, top + fillet * 0.5);
    let square = rounded_box(q - square_center, vec2f(fillet * 0.5 + 0.5, fillet * 0.5), 0.0);
    let hollow = fillet - length(q - vec2f(half_width + fillet, top + fillet));
    return min(body, max(square, hollow));
}

// `hud_placement::EAR_WIDTH`: how far each ear reaches past the notch, pt.
const EAR_WIDTH: f32 = 34.0;
const TAU: f32 = 6.2831853;

// Apple's dark-appearance system colours: the island is black in either
// appearance, as the notch is.
// Gloam semantic sRGB colors from styles/globals.css. The dot HUD
// also uses these roles through rune_ui::glo_theme on the CPU.
const TERRACOTTA_INK: vec3f = vec3f(146.0, 61.0, 33.0) / 255.0;
const TERRACOTTA: vec3f = vec3f(217.0, 119.0, 87.0) / 255.0;
const OLIVE: vec3f = vec3f(100.0, 110.0, 82.0) / 255.0;
const TEAL: vec3f = vec3f(188.0, 209.0, 202.0) / 255.0;
const TEAL_INK: vec3f = vec3f(58.0, 95.0, 83.0) / 255.0;
const LAVENDER: vec3f = vec3f(204.0, 202.0, 220.0) / 255.0;
const LAVENDER_INK: vec3f = vec3f(79.0, 74.0, 120.0) / 255.0;
const CHARCOAL: vec3f = vec3f(21.0, 21.0, 20.0) / 255.0;
const LABEL: vec3f = vec3f(250.0) / 255.0;
const HEADER_CHIP: vec3f = vec3f(51.0) / 255.0;
const OLIVE_INK: vec3f = vec3f(206.0, 212.0, 196.0) / 255.0;
const SUCCESS: vec3f = vec3f(100.0, 196.0, 129.0) / 255.0;

fn segment(point: vec2f, a: vec2f, b: vec2f, radius: f32) -> f32 {
    let pa = point - a;
    let ba = b - a;
    let t = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * t) - radius;
}

// SF Symbols' checkmark, bold.
fn checkmark(p: vec2f) -> f32 {
    let knee = vec2f(-1.2, 2.9);
    return min(segment(p, vec2f(-4.2, -0.2), knee, 0.95), segment(p, knee, vec2f(4.3, -3.6), 0.95));
}

// SF Symbols' exclamationmark: the stroke and its point.
fn exclamation(p: vec2f) -> f32 {
    return min(segment(p, vec2f(0.0, -3.3), vec2f(0.0, 0.8), 0.9), length(p - vec2f(0.0, 3.1)) - 1.0);
}

// Five solid bars on the same baseline. Only their height follows the voice.
fn meter(point: vec2f, aa: f32) -> f32 {
    let profile = array<f32, 5>(0.45, 0.75, 1.0, 0.80, 0.50);
    let rate = array<f32, 5>(1.3, 1.7, 1.5, 1.9, 1.4);
    let clock = u.ears.w;
    let level = sqrt(clamp(u.field.z, 0.0, 1.0));
    var mask = 0.0;
    for (var i = 0; i < 5; i++) {
        let movement = 0.83 + 0.17 * sin(TAU * clock * rate[i] + f32(i));
        let height = 2.0 + 9.0 * level * profile[i] * movement;
        let offset = vec2f((f32(i) - 2.0) * 3.8, 0.0);
        let bar = rounded_box(point - offset, vec2f(1.0, height * 0.5), 1.0);
        mask = max(mask, coverage(bar, aa));
    }
    return mask;
}

// A quiet, indeterminate ellipsis. All three dots stay visible.
fn activity(point: vec2f, aa: f32) -> f32 {
    let clock = u.ears.w;
    var mask = 0.0;
    for (var i = 0; i < 3; i++) {
        let phase = TAU * (clock / 1.6 - f32(i) / 3.0);
        let opacity = select(1.0, 0.69 + 0.31 * cos(phase), clock > 0.0);
        let dot = length(point - vec2f((f32(i) - 1.0) * 5.5, 0.0)) - 1.45;
        mask = max(mask, opacity * coverage(dot, aa));
    }
    return mask;
}

fn status_marks(lead: vec2f, trail: vec2f, aa: f32) -> vec4f {
    let fail = clamp(u.ears.y, 0.0, 1.0);
    let done = clamp(u.ears.x, 0.0, 1.0) * (1.0 - fail);
    let busy = clamp(u.cool, 0.0, 1.0);
    let remaining = 1.0 - done - fail;
    let recording = remaining * (1.0 - busy);
    var result = vec4f(0.0);

    composite(&result, TERRACOTTA, recording * coverage(length(lead) - 2.25, aa));
    composite(&result, LABEL, recording * meter(trail, aa));
    composite(&result, OLIVE_INK, remaining * busy * activity(lead, aa));
    composite(&result, SUCCESS, done * coverage(checkmark(lead), aa));
    composite(&result, TERRACOTTA, fail * coverage(exclamation(lead), aa));
    return result;
}

// Gloam's solid header-chip fill and compact rounded corners.
fn compact_status(point: vec2f, pixel: f32, in_island: bool, island_shape: f32) -> vec4f {
    let half_size = vec2f(24.0, 12.0);
    let anchored = !in_island && u.field.y > 0.5;
    let p = point + vec2f(select(0.0, u.width * 0.5 - half_size.x, anchored), 0.0);
    let aa = pixel * 0.65;
    let busy = clamp(u.cool + u.ears.x + u.ears.y, 0.0, 1.0);
    let lead = p + vec2f(mix(12.0, 0.0, busy), 0.0);
    let trail = p - vec2f(5.0, 0.0);
    let marks = status_marks(lead, trail, aa);

    if (in_island) {
        return vec4f(marks.rgb * u.opacity * island_shape, island_shape);
    }
    let shape = coverage(rounded_box(p, half_size, 8.0), aa);
    return (marks + vec4f(HEADER_CHIP * shape, shape) * (1.0 - marks.a)) * u.opacity;
}

// Split the same compact marks around the MacBook camera when the notch
// indicator uses the menu bar. Keep the housing black as its width grows.
fn ears(window_point: vec2f, island_shape: f32) -> vec4f {
    let notch_half = u.field.x;
    let ear = max(u.island.x - notch_half, 0.0);
    let room = sstep(0.35, 1.0, ear / EAR_WIDTH);
    let scale = mix(0.72, 1.0, room);
    let aa = (0.65 / u.backing_scale + (1.0 - room)) / scale;
    let middle_y = u.island.z + u.island.y * 0.5;
    let inset = notch_half + EAR_WIDTH * 0.5 - 1.0;
    let lead = (window_point - vec2f(-inset, middle_y)) / scale;
    let trail = (window_point - vec2f(inset, middle_y)) / scale;
    let marks = status_marks(lead, trail, aa);
    return vec4f(marks.rgb * u.opacity * room * island_shape, island_shape);
}

// `var<immediate> u: DotUniforms;` on a device with immediates
// (`Painter::new`).
@group(0) @binding(0) var<uniform> u: DotUniforms;
// `MAX_DOTS` (1024) dots, two u16 halves to a u32, four u32 to a vec4.
@group(0) @binding(1) var<uniform> dots: array<vec4u, 256>;

fn dot_value(index: i32) -> vec2f {
    let word = dots[index / 4][index % 4];
    return vec2f(f32(word & 0xffffu), f32(word >> 16u)) / 65535.0;
}

@fragment
fn dot_scope_fragment(in: Varyings) -> @location(0) vec4f {
    let uv = in.uv;
    let position = uv * u.resolution;
    let scale = max(u.scale, 0.001) * max(u.plate_layout.z, 0.01);
    let window_point = (uv * u.resolution - u.resolution * 0.5) / u.backing_scale;
    let point = (window_point - u.plate_layout.xy) / scale;
    let pixel = 1.0 / (u.backing_scale * scale);
    let softness = max(u.softness, 0.0);
    let aa = pixel * 0.75 + softness * 0.72;
    let half_size = vec2f(u.width, u.height) * 0.5;
    let radius = clamp(u.field.x, 0.0, u.height * 0.5);
    let distance = rounded_box(point, half_size, radius);
    let dark = u.dark > 0.5;
    var result = vec4f(0.0);
    let in_island = u.plate_layout.w > 0.5;
    var island_shape = 1.0;
    if (in_island) {
        let island_aa = 0.75 / u.backing_scale;
        island_shape = coverage(island_distance(window_point, u.island), island_aa);
        if (u.field.y > 0.5) {
            return for_target(ears(window_point, island_shape));
        }
    }

    let glass_hud = !in_island && u.field.w > 0.5;
    if (!dots_only && !glass_hud) {
        return for_target(compact_status(point, pixel, in_island, island_shape));
    }

    // Glass meets what is behind it a device pixel sharp; stock keeps its
    // own softer edge.
    let edge_aa = select(aa, pixel * 0.5 + softness * 0.72, glass_hud);
    let shape = coverage(distance, edge_aa) * island_shape;
    if (glass_hud) {
        let depth = clamp(u.glass.x, 0.0, 1.0);
        let glint = clamp(u.glass.y, 0.0, 1.0);
        let shadow_k = 2.0 * clamp(u.glass.w, 0.0, 1.0);
        // A tight contact shadow over a short ambient one.
        let contact_d = rounded_box(point - vec2f(0.0, 0.9), half_size, radius);
        let ambient_d = rounded_box(point - vec2f(0.0, 2.4), half_size, radius);
        let thrown = 0.34 * falloff(contact_d, 1.3) + 0.10 * falloff(ambient_d, 3.6);
        composite(&result, u.shadow.rgb, shadow_k * thrown * (1.0 - shape));

        let wash = (1.0 - sstep(-half_size.y, 2.0, point.y)) * glint * depth * 0.04;
        composite(&result, mix(u.plate.rgb, LABEL, wash), u.plate.a * shape);
    }

    // The dots keep their own plate while hover Lock -> Submit widens the pill.
    let dot_plate = vec2f(u.wing.x, 0.0);
    let dot_half_size = vec2f(select(half_size.x, u.wing.y, u.wing.y > 0.5), half_size.y);

    let columns = i32(u.columns + 0.5);
    let rows = i32(u.rows + 0.5);
    let pitch = u.pitch;
    let center_offset = vec2f(f32(columns) - 1.0, f32(rows) - 1.0) * 0.5;
    let shift = vec2f(u.ears.z, 0.0);
    let i0 = i32(round((point.x - shift.x) / pitch + center_offset.x));
    let j0 = i32(round(point.y / pitch + center_offset.y));
    let unlit = select(0.085, 0.07, dark);
    let full = select(1.0, 0.96, dark);
    let curve = select(0.75, 0.9, dark);
    let presence = 0.5 + 0.5 * max(u.live, u.cool);
    for (var dj = -1; dj <= 1; dj++) {
        for (var di = -1; di <= 1; di++) {
            let i = i0 + di;
            let j = j0 + dj;
            if (i < 0 || j < 0 || i >= columns || j >= rows) {
                continue;
            }
            let center = (vec2f(f32(i), f32(j)) - center_offset) * pitch + shift;
            let cap = -rounded_box(center - dot_plate, dot_half_size, radius);
            let mask = sstep(1.4, 4.6, cap);
            if (mask <= 0.0) {
                continue;
            }
            let value = dot_value(j * columns + i);
            let power = max(value.x, 1e-5);
            let fresh = value.y;
            let row = abs(center.y) / half_size.y;
            var floor_alpha = unlit * (1.0 - 0.7 * sstep(0.35, 0.95, row)) * presence * u.grid;
            // A quiet centreline, not a plate-shaped bed of inactive dots.
            if (dots_only) { floor_alpha = select(0.0, 0.26, j == rows / 2); }
            let alpha = floor_alpha + (full - floor_alpha) * pow(power, curve * mix(1.4, 1.0, fresh));
            let dot_radius = (0.25 + 0.17 * pow(power, 0.6))
                * mix(1.0, mix(0.82, 1.0, fresh), sstep(0.03, 0.2, power)) * pitch;
            let core = clamp(power * power * 1.1, 0.0, 0.9) * mix(0.3, 1.0, fresh);
            let color = mix(u.base.rgb, u.core.rgb, core);
            let from_center = length(point - center);
            if (glass_hud && power > 0.05) {
                let halo = 0.044;
                composite(
                    &result,
                    color,
                    halo * power * power * mask * shape * coverage(from_center - dot_radius * 2.0, aa));
            }
            composite(&result, color, alpha * mask * shape * coverage(from_center - dot_radius, aa));
        }
    }

    result *= u.opacity;
    // The Liquid Glass capsule never reaches the window's edge: whatever its shadow
    // or widened plate leaves there fades out over the last 4 pt so the overlay
    // never shows a faint rectangle.
    if (glass_hud) {
        let edge = min(min(position.x, u.resolution.x - position.x), min(position.y, u.resolution.y - position.y));
        result *= sstep(0.0, 4.0 * u.backing_scale, edge);
    }
    // The island is part of the notch, solid black however faded the
    // plate's contents are.
    if (in_island) {
        result.a += island_shape * (1.0 - result.a);
    }
    return for_target(dithered(result, position));
}

fn glow(distance: f32, radius: f32) -> f32 {
    let outside = max(distance, 0.0);
    return exp2(-outside * outside / max(radius * radius, 0.001));
}

fn screen(destination: ptr<function, vec4f>, color: vec3f, amount_in: f32) {
    let amount = clamp(amount_in, 0.0, 1.0);
    (*destination) = vec4f(1.0 - (1.0 - (*destination).rgb) * (1.0 - color * amount), (*destination).a);
}

// Restored classic slim capsule / red recording bar (`48b588424^`, Labs ›
// Classic indicator). Reads its frame inputs from `u: DotUniforms` (`classic.rs`)
// so `DotUniforms` and `dot_scope_fragment` stay untouched.
@fragment
fn classic_indicator_fragment(in: Varyings) -> @location(0) vec4f {
    let uv = in.uv;
    let position = uv * u.resolution;
    let fit = max(u.plate_layout.z, 0.01);
    let scale = max(u.scale, 0.001) * fit;
    let window_point = (position - u.resolution * 0.5) / max(u.backing_scale, 0.01);
    let point = (window_point - u.plate_layout.xy) / scale;
    let half_size = vec2f(u.width, u.height) * 0.5;
    let radius = u.height * 0.5;
    let distance = rounded_box(point, half_size, radius);
    let lifecycle_softness = max(u.softness, 0.0);
    let edge = (max(fwidth(distance), 0.32) + lifecycle_softness * 0.72)
        / max(u.scale, 0.001);
    let in_island = u.plate_layout.w > 0.5;
    var island_shape = 1.0;
    if (in_island) {
        let island_aa = 0.75 / max(u.backing_scale, 0.01);
        island_shape = coverage(island_distance(window_point, u.island), island_aa);
    }
    let shape = coverage(distance, edge) * island_shape;
    let detail_clarity = exp2(-lifecycle_softness * 0.34);
    var result = vec4f(0.0);

    let time = u.pitch;
    let average_power = clamp(u.columns, 0.0, 1.0);
    let peak_power = clamp(u.rows, 0.0, 1.0);
    let processing = clamp(u.glow, 0.0, 1.0);
    let post_processing = clamp(u.grid, 0.0, 1.0);
    let capturing = clamp(u.live, 0.0, 1.0);
    let editing = clamp(u.cool, 0.0, 1.0);
    let queued_count = min(u.dark, 4.0);
    let line_style = u.base.x;
    let line_count = u.base.y;
    let line_curvature = u.base.z;
    let line_speed = u.base.w;
    let line_sharpness = u.core.x;
    let line_glow = u.core.y;
    let sphere_depth = u.core.z;
    let light_angle = u.core.w;
    let sphere_outline = clamp(u.plate.x, 0.0, 1.0);
    let completion = clamp(u.plate.y, 0.0, 1.0);
    let recording_flash = clamp(u.plate.z, 0.0, 1.0) * (1.0 - processing);
    let completion_flash = sstep(0.0, 0.16, completion)
        * (1.0 - sstep(0.32, 1.0, completion));
    let recording = 1.0 - processing;
    let circularity = 1.0 - sstep(0.5, 2.25, abs(u.width - u.height));

    let red_accent = mix(
        TERRACOTTA,
        OLIVE,
        editing);
    let blue_accent = TEAL;
    let violet_accent = LAVENDER;
    let pipeline_accent = mix(blue_accent, violet_accent, post_processing);
    let accent = mix(red_accent, pipeline_accent, processing);

    let average_activation = sstep(0.0, 0.1, average_power);
    var outer = recording * (
        glow(distance, 4.0 + lifecycle_softness * 0.5) * average_power * 0.72
        + glow(distance, 8.0 + lifecycle_softness) * average_power * 0.36);
    outer += processing * glow(distance, 2.6 + lifecycle_softness) * 0.045;
    outer += glow(distance, 6.0 + lifecycle_softness * 0.5) * completion_flash * 0.22;
    outer += glow(distance, 7.0 + lifecycle_softness * 0.5) * recording_flash * 0.5;
    composite(&result, accent, outer * (1.0 - shape) * island_shape);

    var recording_base = mix(
        TERRACOTTA_INK,
        TERRACOTTA,
        average_power);
    recording_base = mix(recording_base, OLIVE, editing);
    recording_base = mix(recording_base, TERRACOTTA, recording_flash * 0.72);
    let sphere_light = clamp(0.48 - point.x * 0.035 - point.y * 0.045, 0.0, 1.0);
    let blue_base = mix(
        CHARCOAL,
        TEAL_INK,
        sphere_light);
    let violet_base = mix(
        CHARCOAL,
        LAVENDER_INK,
        sphere_light);
    let pipeline_base = mix(blue_base, violet_base, post_processing);
    let base = mix(recording_base, pipeline_base, processing);
    composite(&result, base, shape);

    let inside_edge = clamp(-distance / 4.0, 0.0, 1.0);
    let inner_edge = shape * (1.0 - inside_edge);
    let inner_edge_strength = mix(0.18, sphere_outline * 0.12, processing);
    composite(&result, accent, inner_edge * inner_edge_strength);

    // Match the original Hex recording stack: a padded red fill, a nearly
    // full-width white beam, and a broad peak-driven red glow.
    let beam_point = point - vec2f(0.0, -0.5);
    let red_fill_distance = rounded_box(beam_point, vec2f(22.0, 2.0), 2.0);
    let red_fill = glow(red_fill_distance, 2.0) * shape;
    screen(&result, red_accent, red_fill * average_activation * recording * detail_clarity);

    let white_beam_distance = rounded_box(beam_point, vec2f(21.0, 1.0), 1.0);
    let white_beam = glow(white_beam_distance, 1.0) * shape;
    screen(
        &result,
        LABEL,
        white_beam * average_activation * 0.56 * recording * detail_clarity);

    let peak_half_width = 22.0 * min(peak_power + 0.6, 1.0);
    let peak_distance = rounded_box(beam_point, vec2f(peak_half_width, 2.0), 2.0);
    let peak_beam = glow(peak_distance, 4.0) * shape;
    screen(
        &result,
        red_accent,
        peak_beam * sstep(0.0, 0.1, peak_power) * 0.5 * recording * detail_clarity);

    // Derivatives need uniform control flow, so these are taken before the
    // branches that use them.
    let orb_radius = u.height * 0.5 - 0.6;
    let orb_distance = length(point) - orb_radius;
    let orb_edge = max(fwidth(orb_distance), 0.26);
    let curvature = mix(0.0, 3.0, clamp(line_curvature, 0.0, 1.0));
    let sphere_uv = point / max(orb_radius, 0.001);
    let sweep_coordinate = point.x + sphere_uv.y * sphere_uv.y * curvature;
    let sweep_coordinate_width = fwidth(sweep_coordinate);
    if (processing > 0.0) {
        let orb_mask = coverage(orb_distance, orb_edge) * circularity * island_shape;
        let surface_z = sqrt(max(1.0 - dot(sphere_uv, sphere_uv), 0.0));
        let depth = mix(0.55, 1.45, clamp(sphere_depth, 0.0, 1.0));
        let normal_z = pow(surface_z, depth);
        let light_phase = light_angle * TAU + time * line_speed * 0.22;
        let light_direction = vec2f(cos(light_phase), sin(light_phase));
        let light = clamp(
            0.32 + dot(sphere_uv, light_direction) * 0.18 + normal_z * 0.28,
            0.0,
            1.0);
        let orb_shadow = mix(TEAL_INK, LAVENDER_INK, post_processing);
        let orb_light = mix(TEAL, LAVENDER, post_processing);
        composite(&result, mix(orb_shadow, orb_light, light), orb_mask * processing * detail_clarity);

        let rim = pow(1.0 - normal_z, 2.4);
        composite(&result, pipeline_accent, rim * orb_mask * processing * 0.3 * detail_clarity);

        let style = clamp(line_style, 0.0, 2.0);
        let sharpness = clamp(line_sharpness, 0.0, 1.0);
        let blur_amount = 1.0 - sharpness;
        let highlight_count = clamp(round(line_count), 1.0, 6.0);
        var shine = 0.0;
        var soft_shine = 0.0;
        if (style < 0.5) {
            let focus = clamp(
                dot(sphere_uv, light_direction) * 0.55 + normal_z * 0.72,
                0.0,
                1.0);
            shine = pow(focus, mix(3.0, 12.0, sharpness));
        } else if (style < 1.5) {
            let longitude = atan2(sphere_uv.x, normal_z) / TAU;
            let travel = time * line_speed * 0.11;
            for (var index = 0; index < 6; index++) {
                if (f32(index) >= highlight_count) {
                    break;
                }
                let offset = f32(index) / highlight_count;
                let angular_delta = fract(longitude - travel - offset + 0.5) - 0.5;
                let angular_distance = abs(angular_delta);
                let core = exp2(-pow(angular_distance / 0.018, 2.0));
                let halo_radius = mix(0.025, 0.14, blur_amount);
                let halo = exp2(-pow(angular_distance / halo_radius, 2.0));
                shine = max(shine, core);
                soft_shine = max(soft_shine, halo);
            }
        } else {
            let sweep_travel = orb_radius * 2.0 + 18.0;
            let sweep_start = (time * 38.0 * line_speed) % sweep_travel - orb_radius - 7.0;
            let spacing = mix(7.0, 2.8, (highlight_count - 1.0) / 5.0);
            for (var index = 0; index < 6; index++) {
                if (f32(index) >= highlight_count) {
                    break;
                }
                let line_distance = abs(sweep_coordinate - (sweep_start - f32(index) * spacing));
                let aa = max(sweep_coordinate_width, 0.24);
                let band = 1.0 - sstep(
                    mix(1.4, 0.25, sharpness) - aa,
                    mix(4.8, 1.5, sharpness) + aa,
                    line_distance);
                shine = max(shine, band);
            }
        }
        let shine_color = mix(TEAL, LAVENDER, post_processing);
        let shine_strength = mix(0.16, 0.68, clamp(line_glow, 0.0, 1.0));
        let surface_wrap = orb_mask * mix(0.28, 1.0, normal_z);
        let rim_spill = (1.0 - orb_mask) * glow(orb_distance, 2.2) * island_shape;
        composite(
            &result,
            shine_color,
            soft_shine * (surface_wrap + rim_spill * 0.72) * processing * blur_amount
                * shine_strength * 0.52
                * detail_clarity);
        composite(
            &result,
            shine_color,
            shine * surface_wrap * processing * shine_strength
                * mix(1.0, 0.36, blur_amount) * detail_clarity);
    }

    for (var index = 0; index < 4; index++) {
        if (f32(index) >= queued_count) {
            break;
        }
        let center = vec2f(
            u.width * 0.5 + 10.0 + f32(index) * 3.4,
            0.0);
        let dot_distance = length(point - center) - 0.68;
        let dot_coverage = coverage(dot_distance, 0.22) * island_shape;
        var leading_processing = 0.0;
        if (index == 0) {
            leading_processing = post_processing * capturing;
        }
        let queued_blue = TEAL;
        let dot_color = mix(queued_blue, violet_accent, leading_processing);
        composite(&result, dot_color, dot_coverage * select(0.52, 0.92, index == 0));
    }

    screen(&result, TEAL, shape * completion_flash * 0.32);
    let completion_rim = exp2(-pow(abs(distance) / 0.72, 2.0)) * island_shape;
    screen(&result, LABEL, completion_rim * completion_flash * 0.58);

    screen(&result, TERRACOTTA, shape * recording_flash * 0.36);
    let recording_flash_rim = exp2(-pow(abs(distance) / 0.9, 2.0)) * island_shape;
    screen(&result, TERRACOTTA, recording_flash_rim * recording_flash * 0.82);

    result *= u.opacity;
    if (in_island) {
        result.a += island_shape * (1.0 - result.a);
    }
    return for_target(dithered(result, position));
}
