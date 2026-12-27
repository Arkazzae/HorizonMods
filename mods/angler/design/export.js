// Each exposed voxel face gets its own normal and linear RGB vertex colour.
function glb(o) {
  const { faces, dims } = model(o);
  const count = faces.length * 6;
  const tiles = materialTiles(o);
  const names = Object.keys(tiles);
  const mapped = faces.some((f) => f.uv);
  // Unpainted fittings use a white texel modulated by their vertex colour.
  const image = mapped ? encodeTiles([...Object.values(tiles), Array(256).fill('#ffffff')]) : new Uint8Array();
  const stride = mapped ? 11 : 9;
  const data = new Float32Array(count * stride);
  const binaryLength = data.byteLength + ((image.length + 3) & ~3);
  const radius = dims.map((n) => n / 32);
  let cursor = 0;
  for (const { xyz, axis, sign, col, a, b, normal: faceNormal, uv } of faces) {
    const rgb = [1, 3, 5].map((i) => {
      const channel = parseInt(col.slice(i, i + 2), 16) / 255;
      return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
    });
    const normal = faceNormal ?? [0, 0, 0];
    if (!faceNormal) normal[axis] = sign;
    for (const [u, v] of [
      [-1, -1],
      [1, -1],
      [1, 1],
      [-1, -1],
      [1, 1],
      [-1, 1],
    ]) {
      const point = xyz.slice();
      if (a) {
        for (let i = 0; i < 3; i++) point[i] += (u * a[i] + v * b[i]) * 0.5;
      } else {
        point[(axis + 1) % 3] += u * 0.5 * sign;
        point[(axis + 2) % 3] += v * 0.5;
      }
      data.set(
        point.map((x) => x / 16),
        cursor,
      );
      data.set(normal, cursor + 3);
      data.set(uv ? [1, 1, 1] : rgb, cursor + 6);
      if (mapped) {
        const tile = uv ? names.indexOf(uv[0]) : names.length;
        if (tile < 0) throw Error(o.name + ' missing ' + uv[0]);
        const tx = uv ? uv[1] : 0,
          ty = uv ? uv[2] : 0;
        data.set(
          [(tx + 0.5 + u * 0.48) / 16, (tile * 16 + ty + 0.5 + v * 0.48) / (16 * (names.length + 1))],
          cursor + 9,
        );
      }
      cursor += stride;
    }
  }
  const doc = {
    asset: { version: '2.0', generator: 'Angler' },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ name: o.name, mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0, NORMAL: 1, COLOR_0: 2 }, material: 0 }] }],
    materials: [{ doubleSided: true, pbrMetallicRoughness: { metallicFactor: 0, roughnessFactor: 0.85 } }],
    buffers: [{ byteLength: binaryLength }],
    bufferViews: [{ buffer: 0, byteLength: data.byteLength, byteStride: stride * 4, target: 34962 }],
    accessors: [0, 12, 24].map((byteOffset) => ({
      bufferView: 0,
      byteOffset,
      componentType: 5126,
      count,
      type: 'VEC3',
    })),
  };
  Object.assign(doc.accessors[0], { min: radius.map((x) => -x), max: radius });
  if (mapped) {
    doc.bufferViews.push({ buffer: 0, byteOffset: data.byteLength, byteLength: image.length });
    doc.images = [{ bufferView: 1, mimeType: 'image/png' }];
    doc.samplers = [{ magFilter: 9728, minFilter: 9728, wrapS: 33071, wrapT: 33071 }];
    doc.textures = [{ source: 0, sampler: 0 }];
    doc.materials[0].pbrMetallicRoughness.baseColorTexture = { index: 0 };
    doc.meshes[0].primitives[0].attributes.TEXCOORD_0 = 3;
    doc.accessors.push({ bufferView: 0, byteOffset: 36, componentType: 5126, count, type: 'VEC2' });
  }
  const json = new TextEncoder().encode(JSON.stringify(doc)),
    length = (json.length + 3) & ~3;
  const bytes = new Uint8Array(28 + length + binaryLength);
  const view = new DataView(bytes.buffer);
  function header(offset, ...values) {
    values.forEach((value, i) => view.setUint32(offset + i * 4, value, true));
  }
  header(0, 0x46546c67, 2, bytes.length, length, 0x4e4f534a);
  bytes.fill(32, 20, 20 + length);
  bytes.set(json, 20);
  header(20 + length, binaryLength, 0x004e4942);
  bytes.set(new Uint8Array(data.buffer), 28 + length);
  bytes.set(image, 28 + length + data.byteLength);
  return bytes;
}
function download() {
  const o = displayed(),
    link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([glb(o)], { type: 'model/gltf-binary' }));
  link.download = o.id + '.glb';
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 30000);
}
