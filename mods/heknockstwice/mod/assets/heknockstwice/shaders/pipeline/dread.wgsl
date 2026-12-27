// The same black ink that hides his eyes gets into the player's view.
// All marks are in normalised coordinates, apart from the grain and burlap weave.
fn grain(p: vec2<f32>) -> f32 {
    let v = fract(vec3(p.xyx) * vec3(0.1031,0.1030,0.0973));
    let a = v + dot(v, v.yzx + vec3(33.33));
    return fract((a.x + a.y) * a.z);
}

fn lint(x: f32) -> f32 {
    let a = floor(x);
    return mix(grain(vec2(a,0.)),grain(vec2(a+1.,0.)),smoothstep(0.,1.,fract(x)));
}

// Each branching nerve follows the nearest edge and then tapers into the picture.
fn nerve(q: vec2<f32>, weight: f32, salt: f32) -> f32 {
    let cell = floor(q.x);
    let seed = grain(vec2(cell,salt));
    let along = q.y / max(0.004, weight*(0.1+0.38*seed));
    let curl = lint(3.2*along+cell+salt) - 0.5;
    let x = fract(q.x)-0.25-0.5*seed+0.19*curl+0.024*lint(24.*along);
    let shaft = abs(x) / (0.008 + 0.079*pow(max(0.,1.-along),3.));
    let branch = abs(x-0.32*(along-0.22)+0.017*curl) / 0.008;
    return (1.-smoothstep(0.2,1.3,min(shaft,branch)))*(1.-smoothstep(0.33,1.,along));
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let p = input.screen;
    let q = abs(p);
    let edge = max(q.x,q.y);
    let a = dread[0];
    let b = dread[1];
    let near = a.x;
    let knock = a.y;
    let stare = a.z;
    let above = a.w;
    let cloth = max(b.x,0.);
    let maw = max(-b.x,0.);
    let late = b.y;
    let t = b.z;
    let side = b.w;
    let tick = floor(t*9.);
    let dust = grain(floor(input.pixel*0.52)+tick);
    let coal = vec3(.0009,.00045,.0011);
    let rust = vec3(.23,.015,.006);
    let phase = fract(t*1.03);
    let beat = 0.61+0.39*(exp(-10.*phase)+0.56*exp(-16.*abs(phase-.22)));
    let fear = near*(.69+.07*sin(t*2.7)+.21*side*p.x)+.33*stare+late*beat;
    let top = above * smoothstep(.08,.98,p.y);
    let boundary = max(0.,1.-(1.-p.x*p.x)*(1.-p.y*p.y));
    let spread = clamp(fear+knock*.65+top,0.,1.);
    var alpha = 0.86 * spread * boundary * boundary;
    var ink = mix(coal,rust,late*beat*.68+knock*.14);
    if edge > .44 {
        let v = select(vec2(p.x,1.-q.y),vec2(p.y,1.-q.x),q.x>q.y);
        let seed = select(8.,34.,p.x+p.y>0.);
        let jag = .51*lint(v.x*12.+seed+t*.09)+.31*lint(v.x*47.+seed)+.18*lint(v.x*180.);
        let fringe = smoothstep(.29,.92,spread)*(.35+stare*.31+top*.56+knock*.36+late*.44);
        let stain = v.y-fringe*(.004+.25*jag*jag);
        let veins = nerve(vec2(v.x*8.,v.y),fringe,seed);
        let rim = exp(-128.*abs(stain));
        alpha = max(alpha, (1.-smoothstep(-.02,.04,stain))*spread*.98);
        alpha = max(alpha,veins*spread*.94);
        ink += rust * (rim*.18+veins*.09)*spread;
    }
    // A few broken horizontal masks arrive exactly on the two taps.
    if knock > .001 || stare>.01 {
        let line = floor((p.y+.02)*54.);
        let shift = grain(vec2(line,tick));
        let notch = smoothstep(.71,.95,shift) * smoothstep(.14,.92,q.x+0.28*shift);
        let cut = step(.67,grain(vec2(line*.14,3.))) * notch;
        let fringe = step(.78,fract(p.y*54.));
        ink += vec3(.23,.055,.026)*cut*fringe*knock;
        alpha = max(alpha,cut*(knock+.34*stare));
    }
    // The Postman's sack closes across a ragged seam. Its centre remains open.
    if cloth > 0.001 {
        let u = p.x + 0.035*sin(2.4*t);
        let v = p.y-.105*p.x+.045*sin(t*3.)+.026*lint(u*11.);
        let gap = abs(v)+0.14*p.x*p.x-1.42+1.25*cloth;
        let fibre = lint(193.*u+sign(v)*17.);
        let seam = gap+.13*pow(fibre,5.);
        let weave = input.pixel*.083 + vec2(t*1.6,sin(t*4.4)*1.8);
        let bands = cos(weave*6.28318);
        let cross = select(bands.x,bands.y,fract(.5*(floor(weave.x)+floor(weave.y)))>.2);
        let yarn = .47+.22*cross+.25*dust+.12*grain(floor(weave));
        let thread = exp(-19.*abs(seam));
        let jute = vec3(.15,.061,.018)*yarn*(.09+.66*thread+.14*fibre);
        let mask = smoothstep(-.024,.018,seam);
        ink = mix(ink,jute,mask);
        alpha = mix(alpha,.98,mask);
    }
    // Two ragged edges meet vertically like the split in the Sack's face.
    if maw > .001 {
        let v = p.y + .08 * sin(t*2.7);
        let x = p.x + .042 * sin(v*4.+t) + .022*(lint(v*13.)-.5);
        let fibre = lint(v*104.+17.*sign(x));
        let gap = max(0.,1.01-maw);
        let seam = abs(x) + .26*v*v + .052*pow(fibre,3.) - 1.53*gap*gap;
        let weave = input.pixel*.071+vec2(sign(x)*maw*21.,.95*t);
        let bands = cos(weave*6.28318);
        let yarn = .45+.17*bands.x+.17*bands.y+.24*dust;
        let contour = exp(-24.*abs(seam));
        let thread = smoothstep(.83,.95,lint(18.*v+sign(x)*11.))*exp(-14.*abs(seam-.035));
        let fabric = coal + vec3(.14,.046,.017)*yarn*(.09+.87*contour+.6*thread);
        let closed = smoothstep(.80,1.,maw);
        let shade = smoothstep(.25,.55,maw);
        ink = mix(ink, mix(fabric,coal,closed),shade);
        alpha = max(alpha, max(closed,shade*(.68+.32*smoothstep(-.018,.011,seam))));
    }
    let lid = dread[2].x;
    if lid > 0.0 {
        let cover = smoothstep(0.94,1.05,q.y + 0.13*p.x*p.x + lid*1.1);
        ink = mix(ink,coal,cover);
        alpha = max(alpha,cover);
    }
    return vec4(ink + vec3(.006*dust*dust*alpha),clamp(alpha*(.96+.06*dust),0.,1.));
}
