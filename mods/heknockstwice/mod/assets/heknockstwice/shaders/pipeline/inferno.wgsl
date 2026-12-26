// Embers behind a cold eclipse. World-space rays keep the clouds fixed as the camera turns.
fn ash_hash(p: vec2<f32>) -> f32 {
    let v = fract(vec3(p.xyx) * vec3(0.1031,0.1030,0.0973));
    let a = v + dot(v, v.yzx + vec3(33.33));
    return fract((a.x + a.y) * a.z);
}

fn ash_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let u = smoothstep(vec2(0.), vec2(1.), fract(p));
    return mix(mix(ash_hash(i), ash_hash(i+vec2(1.,0.)), u.x),
               mix(ash_hash(i+vec2(0.,1.)), ash_hash(i+vec2(1.)), u.x), u.y);
}

fn smoke(p: vec2<f32>) -> f32 {
    let r = mat2x2<f32>(vec2(1.82,0.97),vec2(-0.97,1.82));
    let a = r * p;
    let b = r * a;
    return 0.53*ash_noise(p) + 0.27*ash_noise(a) + 0.14*ash_noise(b) + 0.06*ash_noise(r*b);
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    // Horizon uses reversed depth. Even the most distant LOD tile has positive depth.
    if pipeline_scene_depth(input) > 0.0 { discard; }
    let ray = normalize(input.position - frame.eye);
    let t = frame.time;
    let h = max(0., ray.y);
    let p = ray.xz * (2.1 / (0.25+h));
    let wind = vec2(0.013, -0.003) * t;
    let curl = smoke(p*1.35 + wind);
    let soot = smoke(p*2.35 + vec2(curl, 0.45*curl) - wind*1.6);
    let fissure = pow(max(0.,1.-abs(soot-.46)*6.),3.);
    let coal = vec3(.006,.0014,.006);
    let burn = vec3(.69,.046,.006);
    let heat = exp(-3.2*h) * (0.38 + 1.65*curl);
    var sky = mix(coal, burn, heat * (1.-smoothstep(.24,.73,soot)));
    sky += vec3(.29,.026,.004)*fissure*heat;
    // The arch is off the axis of the inverted tree, to the left on arrival.
    let axis = normalize(vec3(-.44,.55,-1.));
    let d = length(ray-axis);
    let ring = abs(d-.123);
    let corona = vec3(1.,.165,.018) * (.4+curl) * (exp(-19.*ring)*.46 + exp(-200.*ring)*1.6);
    sky += corona * (1. - smoothstep(.49,.74,soot));
    sky = mix(vec3(.002,.00065,.0025), sky, smoothstep(.116,.123,d));
    // A lower, slower bank of ash passes in front of the disc.
    let veil = smoothstep(.59,.79,smoke(1.3*p+wind*2.6+7.));
    sky = mix(sky, coal, veil*.92);
    return vec4(mix(vec3(.023,.002,.006), sky, smoothstep(-.05,.14,ray.y)), 1.);
}
