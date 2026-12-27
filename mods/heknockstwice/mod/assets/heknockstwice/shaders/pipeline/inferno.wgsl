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

// Distant copies of the flooded causeway. Intersect concentric cylinders
// around the valley so each layer has a stable world position and parallax.
// The figures are silhouettes only. No data comes from other players.
fn other_valleys(base: vec3<f32>, ray: vec3<f32>, camera: vec3<f32>, ash: f32) -> vec3<f32> {
    if ray.y > .48 || ray.y < -.12 { return base; }
    let dir = normalize(ray.xz);
    let tangent = dot(camera.xz, dir);
    let lateral2 = max(0., dot(camera.xz, camera.xz) - tangent*tangent);
    let slope = ray.y / max(.001, length(ray.xz));
    let bank = vec3(.145,.018,.012) * (.58 + ash);
    var sky = mix(base, bank, .67*(1.-smoothstep(.0,.17,abs(ray.y-.034))));
    for (var layer = 4; layer >= 0; layer -= 1) {
        let n = f32(layer);
        let radius = 235. * exp2(n);
        let depth = sqrt(max(1.,radius*radius-lateral2)) - tangent;
        let y = camera.y + depth*slope;
        if y < -16. || y > 115. { continue; }
        let hit = camera.xz + dir*depth;
        let count = 12.*exp2(n);
        let along = atan2(hit.x,hit.y) * count / 6.2831853 + 0.39 + 0.437*n;
        let cell = floor(along);
        let id = vec2(cell-count*floor(cell/count),n+9.+valley_origin[0].w);
        let seed = ash_hash(id);
        let size = .66 + .42*ash_hash(id+6.);
        let x = (fract(along)-.5 + .12*(seed-.5)) * 123. / size;
        let floor_y = 2. + 24.*seed + 11.*n;
        let h = (y-floor_y)/size;
        let ax = abs(x);
        let mist = clamp(.09+.175*n+.09*ash,0.,.94);
        let dark = mix(vec3(.003,.001,.003),bank,mist);
        let edge = mix(vec3(.011,.003,.006),bank,mist);
        // Fractured, narrow strip of land. Interrupt the underside with
        // small blocks to avoid a continuous hard line on the horizon.
        let chip = ash_hash(vec2(floor(x/4.),seed));
        if ax < 46. && h < .4 && h > -2.-chip*3. && (ax < 36. || chip>.4) {
            sky = select(dark, edge, h > -.4);
        }
        let side = select(-1.,1.,seed>.5);
        let gate = abs(x-25.*side);
        if gate<6. && h>0. && h<9. && (gate>4.2 || h>7.5) { sky=dark; }
        let door = abs(x+30.*side);
        if door < 3. && h>0. && h<6. {
            sky=dark;
            if door<.95 && h<3.6 {sky=mix(vec3(.54,.32,.19),bank,mist);}
        }
        // A single, motionless person stranded on each road.
        let body = abs(x+16.*side);
        if h>0. && h<4.2 && body<select(.72,.49,h>3.1) {sky=dark;}
        let v = h-7.;
        if v>0. && v<59. {
            let width = min(8.,min(1.+floor(v*.41),65.-v));
            if ax<width {
                sky=select(dark,edge,x>width*.62);
                let slit = 1.-smoothstep(.24,.56+depth*.0008,ax);
                if v>8. && v<52. {
                    sky+=vec3(.31,.038,.006)*slit*(1.-mist)*(.55+.45*seed);
                }
            }
        }
        if abs(x-12.*side)<1. && h>26. && h<31.+seed*9. {sky=dark;}
    }
    return sky;
}


// A silhouette behind the low cloud deck, far beyond the last causeway.
fn limb(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, widths: vec2<f32>) -> f32 {
    let v=b-a;
    let u=clamp(dot(p-a,v)/dot(v,v),0.,1.);
    return length(p-a-v*u)-mix(widths.x,widths.y,u);
}

fn watcher(sky: vec3<f32>, ray: vec3<f32>, soot: f32, t: f32) -> vec3<f32> {
    let forward=dot(ray.xz,vec2(-.85749,-.514496));
    if forward < .55 {return sky;}
    let p=vec2(dot(ray.xz,vec2(.514496,-.85749)),ray.y)/forward;
    if abs(p.x)>.55 || p.y>.94 || p.y<.03 {return sky;}
    let q=floor(p*162.)/162.;
    let head=q-vec2(.014,.555);
    let h=vec2(head.x*.98-head.y*.19,head.y*.98+head.x*.19);
    let horn=vec2(abs(h.x),h.y);
    // Asymmetrical shoulders, bent elbows and long cuffs.
    var d=limb(q,vec2(.01,.045),vec2(-.018,.33),vec2(.17,.135));
    d=min(d,limb(q,vec2(-.181,.402),vec2(.17,.363),vec2(.069,.075)));
    d=min(d,limb(q,vec2(-.175,.399),vec2(-.26,.24),vec2(.066,.041)));
    d=min(d,limb(q,vec2(-.26,.24),vec2(-.34,.04),vec2(.042,.027)));
    d=min(d,limb(q,vec2(.164,.37),vec2(.26,.26),vec2(.072,.048)));
    d=min(d,limb(q,vec2(.26,.26),vec2(.27,.105),vec2(.044,.033)));
    d=min(d,limb(q,vec2(.008,.53),vec2(-.02,.405),vec2(.063,.1)));
    d=min(d,length((h-vec2(0.,-.015))*vec2(1.,.88))-.102);
    // Bent horns and the folded cap with its dangling pompom.
    d=min(d,limb(horn,vec2(.079,.039),vec2(.17,.096),vec2(.039,.031)));
    d=min(d,limb(horn,vec2(.17,.096),vec2(.255,.025),vec2(.031,.018)));
    d=min(d,limb(horn,vec2(.255,.025),vec2(.306,.128),vec2(.018,.001)));
    d=min(d,limb(h,vec2(-.094,.069),vec2(.092,.069),vec2(.029)));
    d=min(d,limb(h,vec2(-.007,.105),vec2(-.125,.178),vec2(.087,.033)));
    d=min(d,limb(h,vec2(-.125,.178),vec2(-.211,.113),vec2(.033,.016)));
    d=min(d,length(h-vec2(-.213,.101))-.024);
    if d>.012 {return sky;}
    let fog=smoke(5.*p+vec2(-t*.010,.22));
    let veil=smoothstep(.04,.44,p.y)*(.96-.69*smoothstep(.46,.79,fog));
    var shadow=vec3(.006,.002,.006)+vec3(.044,.008,.006)*soot*soot;
    let mask=length(h*vec2(1.,.86));
    shadow+=vec3(.095,.046,.026)*(1.-smoothstep(.056,.095,mask))*(1.-fog);
    if abs(h.y-.005)<.023 && abs(h.x)<.115 {shadow=vec3(.0006);}
    if abs(h.x)<.053 && abs(h.y+.051-6.8*h.x*h.x)<.004 {shadow=vec3(.0004);}
    return mix(sky,shadow,veil*(1.-smoothstep(-.004,.003,d)));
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
    // Keep the eclipse clear of the obelisk when viewed from the first threshold.
    let axis = normalize(vec3(-.44,.55,-1.));
    let d = length(ray-axis);
    let radius = .123+.198*valley_origin[1].x;
    let ring = abs(d-radius);
    let corona = vec3(1.,.165,.018) * (.4+curl) * (exp(-19.*ring)*.46 + exp(-200.*ring)*1.6);
    sky += corona * (1. - smoothstep(.49,.74,soot));
    sky = mix(vec3(.002,.00065,.0025), sky, smoothstep(radius-.007,radius,d));
    // A lower, slower bank of ash passes in front of the disc.
    let veil = smoothstep(.59,.79,smoke(1.3*p+wind*2.6+7.));
    sky = mix(sky, coal, veil*.92);
    if valley_origin[1].y>.5 { sky=watcher(sky,ray,soot,t); }
    let horizon = mix(vec3(.038,.006,.008), sky, smoothstep(.015,.22,ray.y));
    let camera = valley_origin[0].xyz;
    return vec4(other_valleys(horizon, ray, camera, curl), 1.);
}
