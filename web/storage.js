// Saved games in IndexedDB.
let db;
const open = () => (db ??= new Promise((resolve, reject) => {
  const r = indexedDB.open('ssasr', 2);
  r.onupgradeneeded = () => {
    const names = r.result.objectStoreNames;
    if (names.contains('jars')) r.result.deleteObjectStore('jars');       // an earlier version kept the player's JAR files
    if (!names.contains('saves')) r.result.createObjectStore('saves');
  };
  r.onsuccess = () => resolve(r.result);
  r.onerror = () => reject(r.error);
}));

async function run(mode, use) {
  const t = (await open()).transaction('saves', mode);
  const r = use(t.objectStore('saves'));
  return new Promise((resolve, reject) => {
    t.oncomplete = () => resolve(r.result);
    t.onerror = t.onabort = () => reject(t.error);
  });
}
export const load = (key) => run('readonly', (s) => s.get(key));
export const save = (key, value) => run('readwrite', (s) => s.put(value, key));
