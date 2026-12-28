// Client for the Studio HTTP API (mods/frostui/design/studio.py). The game
// owns its resources. It receives layout values and user media, and returns
// finished frames, so no Java texture ever enters a project.
(() => {
  'use strict';
  const FrostUI = (globalThis.FrostUI ??= {});
  const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

  class Studio {
    #base;
    #listeners = { frame: new Set(), status: new Set() };
    #uploaded = new Map();
    #next = null;
    #shown = null;
    #sending = false;
    #open = true;
    #online = true;

    constructor(base, status) {
      this.#base = base;
      this.status = Object.freeze(status);
      this.#receive();
    }

    /** True once the game has drawn a frame and while it keeps answering. */
    get ready() {
      return this.#online && this.status.state === 'ready';
    }

    /**
     * "frame" passes a PNG Blob for every new picture of the game. "status"
     * passes the status. Returns a function that stops listening.
     */
    on(event, listener) {
      const listeners = this.#listeners[event];
      if (!listeners) throw new TypeError(`Unknown event "${event}"`);
      listeners.add(listener);
      return () => listeners.delete(listener);
    }

    #emit(event, value) {
      for (const listener of [...this.#listeners[event]]) listener(value);
    }

    #update(changes, online = true) {
      const status = { ...this.status, ...changes };
      const changed = online !== this.#online || status.state !== this.status.state;
      this.status = Object.freeze(status);
      this.#online = online;
      if (changed) this.#emit('status', this.status);
    }

    async #request(method, path, type, body) {
      return request(this.#base + path, { method, body, ...(type && { headers: { 'Content-Type': type } }) });
    }

    /** Draw a scene from project.scene(). Only the latest call matters. */
    show(scene, media = {}) {
      this.#next = this.#shown = { scene, media };
      this.#send();
    }

    async #send() {
      if (this.#sending) return;
      this.#sending = true;
      try {
        while (this.#next && this.#open) {
          const { scene, media } = this.#next;
          this.#next = null;
          // Upload only what the scene draws, and each payload just once.
          const names = scene.items.filter(({ art }) => art).map(({ art }) => 'image' + (art - 1));
          if (scene.video) names.push('video');
          for (const name of new Set(names)) {
            if (this.#uploaded.get(name) === media[name]) continue;
            await this.#request('PUT', '/media/' + name, 'application/octet-stream', media[name]);
            this.#uploaded.set(name, media[name]);
          }
          await this.#request('PUT', '/scene', 'application/json', JSON.stringify(scene));
        }
      } catch (error) {
        if (error instanceof FrostUI.FrostError) console.error(error.message);
        else this.#update({}, false);
      } finally {
        this.#sending = false;
      }
    }

    // Studio holds each request until the game draws something new.
    async #receive() {
      let after = 0;
      while (this.#open) {
        if (globalThis.document?.hidden) {
          await pause(250);
          continue;
        }
        try {
          const response = await this.#request('GET', '/frame?after=' + after);
          if (!this.#online) {
            // Studio may have restarted with an empty profile.
            this.#uploaded.clear();
            this.#next ??= this.#shown;
            this.#update({ state: 'starting' });
            this.#send();
          }
          if (response.status !== 200) continue;
          after = Number(response.headers.get('ETag').replaceAll('"', ''));
          const frame = await response.blob();
          this.#update({ state: 'ready', frame: after });
          this.#emit('frame', frame);
        } catch {
          this.#update({}, false);
          await pause(1000);
        }
      }
    }

    close() {
      this.#open = false;
    }
  }

  async function request(url, options) {
    const response = await fetch(url, { cache: 'no-store', ...options });
    if (response.ok) return response;
    const body = await response.json().catch(() => null);
    throw new FrostUI.FrostError('studio', { status: response.status, reason: body?.error?.message ?? '' });
  }

  /** Connect to tools/frostui studio. Rejects when it is not running. */
  async function connect(origin = 'http://127.0.0.1:18634') {
    const base = origin + '/api/v1';
    return new Studio(base, await (await request(base + '/status')).json());
  }

  FrostUI.studio = { connect };
})();
