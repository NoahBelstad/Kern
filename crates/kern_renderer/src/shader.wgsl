@group(0) @binding(0) var t_diffuse: texture_2d<f32>;
@group(0) @binding(1) var s_diffuse: sampler;

struct CameraUniform {
    view_proj: mat4x4<f32>,
};

@group(1) @binding(0) var<uniform> camera: CameraUniform;

struct LightUniform {
    position: vec3<f32>,
    intensity: f32,
    color: vec3<f32>,
    shadows_enabled: u32,
};

@group(2) @binding(0) var<uniform> light: LightUniform;
@group(2) @binding(1) var t_shadow: texture_depth_cube;
@group(2) @binding(2) var s_shadow: sampler_comparison;

struct ShadowUniform {
    view_proj: mat4x4<f32>,
    light_pos: vec3<f32>,
    _pad: f32,
};

@group(3) @binding(0) var<uniform> shadow_uniform: ShadowUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) normal: vec3<f32>,
};

struct InstanceInput {
    @location(3) model_0: vec4<f32>,
    @location(4) model_1: vec4<f32>,
    @location(5) model_2: vec4<f32>,
    @location(6) model_3: vec4<f32>,
};

struct ShadowVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
};

@vertex
fn vs_shadow(model: VertexInput, instance: InstanceInput) -> ShadowVertexOutput {
    let model_matrix = mat4x4<f32>(
        instance.model_0,
        instance.model_1,
        instance.model_2,
        instance.model_3,
    );
    let world_pos = model_matrix * vec4<f32>(model.position, 1.0);

    var out: ShadowVertexOutput;
    out.world_pos = world_pos.xyz;
    out.clip_position = shadow_uniform.view_proj * world_pos;
    return out;
}

@fragment
fn fs_shadow(in: ShadowVertexOutput) {}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
    @location(1) world_pos: vec3<f32>,
    @location(2) world_normal: vec3<f32>,
};

@vertex
fn vs_main(model: VertexInput, instance: InstanceInput) -> VertexOutput {
    let model_matrix = mat4x4<f32>(
        instance.model_0,
        instance.model_1,
        instance.model_2,
        instance.model_3,
    );
    let world_pos = model_matrix * vec4<f32>(model.position, 1.0);
    let normal_matrix = mat3x3<f32>(
        instance.model_0.xyz,
        instance.model_1.xyz,
        instance.model_2.xyz,
    );

    var out: VertexOutput;
    out.tex_coords = model.tex_coords;
    out.world_pos = world_pos.xyz;
    out.world_normal = normalize(normal_matrix * model.normal);
    out.clip_position = camera.view_proj * world_pos;
    return out;
}

fn perspective_depth(z: f32, near: f32, far: f32) -> f32 {
    let clamped_z = max(z, near);
    return (far * (clamped_z - near)) / (clamped_z * (far - near));
}

fn cube_face_forward(v: vec3<f32>) -> vec3<f32> {
    let a = abs(v);
    if (a.x >= a.y && a.x >= a.z) {
        return vec3<f32>(sign(v.x), 0.0, 0.0);
    }
    if (a.y >= a.x && a.y >= a.z) {
        return vec3<f32>(0.0, sign(v.y), 0.0);
    }
    return vec3<f32>(0.0, 0.0, sign(v.z));
}

fn compute_shadow(world_pos: vec3<f32>, world_normal: vec3<f32>, light_pos: vec3<f32>) -> f32 {
    let biased_pos = world_pos + normalize(world_normal) * 0.015;
    let to_frag = biased_pos - light_pos;
    let fwd = cube_face_forward(to_frag);
    let z_dist = max(dot(to_frag, fwd), 0.0);

    let near = 0.2;
    let far = 35.0;
    let compare_depth = clamp(perspective_depth(z_dist, near, far), 0.0, 1.0);

    let dir = normalize(vec3<f32>(-to_frag.x, to_frag.y, to_frag.z));

    let ref_up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(dir.y) > 0.99);
    let tangent = normalize(cross(ref_up, dir));
    let bitangent = cross(dir, tangent);

    // Unrolled radial + diagonal taps (no loop) for rounder edge falloff
    let spread = 0.008;
    let diag = spread * 0.70710678;

    let s0 = textureSampleCompareLevel(t_shadow, s_shadow, dir, compare_depth);
    let s1 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir + tangent * spread), compare_depth);
    let s2 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir - tangent * spread), compare_depth);
    let s3 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir + bitangent * spread), compare_depth);
    let s4 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir - bitangent * spread), compare_depth);

    let s5 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir + tangent * diag + bitangent * diag), compare_depth);
    let s6 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir - tangent * diag + bitangent * diag), compare_depth);
    let s7 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir + tangent * diag - bitangent * diag), compare_depth);
    let s8 = textureSampleCompareLevel(t_shadow, s_shadow, normalize(dir - tangent * diag - bitangent * diag), compare_depth);

    return (s0 + s1 + s2 + s3 + s4 + s5 + s6 + s7 + s8) / 9.0;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let albedo = textureSample(t_diffuse, s_diffuse, in.tex_coords).rgb;

    if (light.intensity <= 0.0) {
        return vec4<f32>(albedo * 0.15, 1.0);
    }

    let n = normalize(in.world_normal);
    let to_light = light.position - in.world_pos;
    let dist = max(length(to_light), 0.001);
    let l = to_light / dist;

    let ndotl = max(dot(n, l), 0.0);
    let attenuation = 1.0 / (1.0 + 0.0015 * dist * dist);

    var visibility = 1.0;
    if (light.shadows_enabled != 0u) {
        visibility = compute_shadow(in.world_pos, n, light.position);
    }

    // Gentle bounce/ambient lift so shadowed areas keep subtle light wrap instead of pure black
    let bounce = albedo * light.color * (0.14 + 0.08 * (1.0 - visibility));
    let direct = albedo * light.color * light.intensity * ndotl * attenuation * visibility;

    return vec4<f32>(bounce + direct, 1.0);
}
