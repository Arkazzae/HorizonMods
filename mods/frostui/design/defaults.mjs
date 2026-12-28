import { writeFileSync } from 'node:fs';
import '../../../web/defaults.js';

// The native source archive includes only Rust files in src/.
const json = JSON.stringify(globalThis.vanillaDefaults, null, 2) + '\n';
writeFileSync(
  new URL('../mod/src/defaults.rs', import.meta.url),
  'pub const DEFAULTS: &[u8] = ' + JSON.stringify(json) + '.as_bytes();\n',
);
