// Where the game's own files are. Run by itself it fetches the few that the wiki needs from Mojang, for a
// computer without the game, such as the one on GitHub that builds the pages:
//
//   node wiki/minecraft.mjs FOLDER        then build with MINECRAFT_DIR=FOLDER
import { createHash } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname } from 'node:path';

export const version = '26.4.1';
export const game = process.env.MINECRAFT_DIR ?? `${homedir()}/.local/share/horizon-launcher/minecraft`;
/** The only file outside the game's archive. English is inside. */
export const polish = 'minecraft/lang/pl_pl.json';

async function fetched(url, sha1) {
  const answer = await fetch(url);
  if (!answer.ok) throw Error(`${url} answered ${answer.status}`);
  const file = Buffer.from(await answer.arrayBuffer());
  if (sha1 && createHash('sha1').update(file).digest('hex') !== sha1) throw Error(`${url} came damaged`);
  return file;
}

if (import.meta.main) {
  const folder = process.argv[2];
  if (!folder) throw Error('usage: node wiki/minecraft.mjs FOLDER');
  const save = (path, file) => {
    mkdirSync(dirname(`${folder}/${path}`), { recursive: true });
    writeFileSync(`${folder}/${path}`, file);
    return file;
  };
  const { versions } = JSON.parse(await fetched('https://piston-meta.mojang.com/mc/game/version_manifest_v2.json'));
  const listed = versions.find((v) => v.id === version);
  if (!listed) throw Error(`Mojang lists no Minecraft ${version}`);
  const { downloads, assetIndex } = JSON.parse(await fetched(listed.url, listed.sha1));
  save(`versions/${version}/${version}.jar`, await fetched(downloads.client.url, downloads.client.sha1));
  const index = save(`assets/indexes/${assetIndex.id}.json`, await fetched(assetIndex.url, assetIndex.sha1));
  const { hash } = JSON.parse(index).objects[polish];
  const object = `${hash.slice(0, 2)}/${hash}`;
  save(`assets/objects/${object}`, await fetched(`https://resources.download.minecraft.net/${object}`, hash));
  console.log(`Minecraft ${version} for the wiki is in ${folder}`);
}
