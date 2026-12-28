// The look of the real game. Its textures belong to Mojang, so this repository
// and the bundled editor do not include them. The browser reads the few it needs
// from Mojang's own servers, as a launcher does, and keeps them for later visits.
//
//   stage.use(await FrostUI.minecraft.open());
(() => {
  'use strict';
  const FrostUI = (globalThis.FrostUI ??= {});
  const version = '26.3';
  // From the version's manifest: downloads.client and assetIndex. Both servers
  // name files by SHA-1, so they never change.
  const client = {
    url: 'https://piston-data.mojang.com/v1/objects/e877b6a07acd633fb3bb475002175cec036e7b87/client.jar',
    size: 41483720,
  };
  const panorama = [
    '479ad40b906b87eab6d9eaa66f273226988dc2b2',
    '6a84d4afab797aaf9f6ad283ebcd5899493c5c64',
    'a9368ad23ea1b7517cc2fdf5b3d73cec45a045db',
    '4e260704b88f2cd57fbc05abcd1a4264df733f91',
    '17229c85a056fa9e97e9b025fd76e1e081b36317',
    '61331fc97f54d2f7500cdbb14d16bc1244539272',
  ];
  const patience = 20000;

  // About 5 MB of the 40 MB archive: its index and the interface textures.
  const archive = {
    size: client.size,
    async read(start, end) {
      for (let attempt = 0; attempt < 4; attempt++) {
        const stop = new AbortController();
        const timer = setTimeout(() => stop.abort(), patience);
        try {
          const response = await fetch(client.url, {
            headers: { Range: `bytes=${start}-${end - 1}` },
            cache: 'no-store',
            credentials: 'omit',
            referrerPolicy: 'no-referrer',
            signal: stop.signal,
          });
          if (response.status === 206) return await response.arrayBuffer();
          // The server sometimes starts to send the whole archive. Hang up.
          stop.abort();
        } finally {
          clearTimeout(timer);
        }
      }
      throw new FrostUI.FrostError('no-minecraft');
    },
  };

  // This server does not let a page read the pictures, only show them.
  function picture(hash) {
    return new Promise((resolve, reject) => {
      const image = new Image();
      image.referrerPolicy = 'no-referrer';
      image.onload = () => resolve(image);
      image.onerror = () => reject(new FrostUI.FrostError('no-minecraft'));
      image.src = `https://resources.download.minecraft.net/${hash.slice(0, 2)}/${hash}`;
      setTimeout(image.onerror, patience);
    });
  }

  const settled = (request) =>
    new Promise((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
  async function shelf(mode) {
    const request = indexedDB.open('frostui', 1);
    request.onupgradeneeded = () => request.result.createObjectStore('textures');
    const database = await settled(request);
    const store = database.transaction('textures', mode).objectStore('textures');
    database.onversionchange = () => database.close();
    return store;
  }
  // A new list of textures must not find an older copy.
  const key = [version, ...FrostUI.packs.wanted].join();

  async function textures() {
    try {
      const kept = await settled((await shelf('readonly')).get(key));
      if (kept) return kept;
    } catch {
      // Private windows may refuse storage. Download again.
    }
    const files = await FrostUI.packs.extract(archive);
    try {
      const store = await shelf('readwrite');
      store.clear();
      store.put(files, key);
    } catch {
      // As above. The next visit downloads them again.
    }
    return files;
  }

  /** The textures of this Minecraft version as a pack. */
  async function open() {
    const pictures = Promise.allSettled(panorama.map(picture));
    try {
      const images = await FrostUI.packs.decode(await textures());
      (await pictures).forEach(({ value }, i) => value && (images[FrostUI.packs.faces[i]] = value));
      return new FrostUI.packs.Pack(images);
    } catch (cause) {
      throw new FrostUI.FrostError('no-minecraft', { cause });
    }
  }

  FrostUI.minecraft = { version, open };
})();
