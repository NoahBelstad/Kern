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
fn fs_shadow(in: ShadowVertexOutput) {
    let _dist = length(in.world_pos - shadow_uniform.light_pos);
}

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

fn sample_shadow_tap(dir: vec3<f32>, offset: vec3<f32>, compare_depth: f32) -> f32 {
    let d = normalize(dir + offset);
    return textureSampleCompare(t_shadow, s_shadow, d, compare_depth);
}

fn compute_shadow(world_pos: vec3<f32>, light_pos: vec3<f32>) -> f32 {
    let to_frag = world_pos - light_pos;
    let abs_d = abs(to_frag);
    // Distance along the active cubemap face's viewing axis
    let face_depth = max(abs_d.x, max(abs_d.y, abs_d.z));

    let near = 0.2;
    let far = 400.0;
    let bias = 0.0015;
    let compare_depth = clamp(perspective_depth(face_depth, near, far) - bias, 0.0, 1.0);

    let dir = normalize(to_frag);
    let eps = 0.0015;

    var sum = 0.0;
    sum += sample_shadow_tap(dir, vec3<f32>(0.0, 0.0, 0.0), compare_depth);
    sum += sample_shadow_tap(dir, vec3<f32>(eps, 0.0, 0.0), compare_depth);
    sum += sample_shadow_tap(dir, vec3<f32>(-eps, 0.0, 0.0), compare_depth);
    sum += sample_shadow_tap(dir, vec3<f32>(0.0, eps, 0.0), compare_depth);
    sum += sample_shadow_tap(dir, vec3<f32>(0.0, -eps, 0.0), compare_depth);
    return sum / 5.0;
}


@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let albedo = textureSample(t_diffuse, s_diffuse, in.tex_coords).rgb;

    // Without a light in the scene, keep a dim baseline so nothing is invisible.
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
        visibility = compute_shadow(in.world_pos, light.position);
    }

    let ambient = albedo * 0.08;
    let direct = albedo * light.color * light.intensity * ndotl * attenuation * visibility;

    return vec4<f32>(ambient + direct, 1.0);
}
