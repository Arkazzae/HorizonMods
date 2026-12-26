// One line of the inverse Fourier transform in a workgroup: the textbook radix-2 method (Cooley and Tukey, 1965). Two
// complex numbers travel together in each vec4. Put the input into `line` at `line_place(i)`, then every invocation gets
// its own point of the result.

var<workgroup> line: array<vec4<f32>, 256>;

fn line_place(i: u32) -> u32 {
    return reverseBits(i) >> 25u;
}

fn line_sum(i: u32) -> vec4<f32> {
    var here = 0u;
    for (var gap = 1u; gap < TILE; gap = gap << 1u) {
        workgroupBarrier();
        let low = i & ~gap;
        let angle = PI * f32(i & (gap - 1u)) / f32(gap);
        let v = line[here + low + gap];
        let turned = v * cos(angle) + vec4<f32>(-v.y, v.x, -v.w, v.z) * sin(angle);
        line[TILE - here + i] = line[here + low] + select(turned, -turned, (i & gap) != 0u);
        here = TILE - here;
    }
    workgroupBarrier();
    return line[here + i];
}
