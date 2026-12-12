// Streaming ZIP writer: constant memory, no temp archive on disk.
// Entries use a data descriptor (flag bit 3), UTF-8 names (bit 11), ZIP64 fields when a size needs them.

const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

export class Crc32 {
  private state = 0xffffffff;
  update(chunk: Uint8Array): void {
    let c = this.state;
    for (let i = 0; i < chunk.length; i++) c = CRC_TABLE[(c ^ chunk[i]) & 0xff] ^ (c >>> 8);
    this.state = c;
  }
  get value(): number { return (this.state ^ 0xffffffff) >>> 0; }
}

export type ZipEntry = {
  /** Path inside the archive, forward slashes. */
  name: string;
  size: number;
  mtime?: number;
  compress?: boolean;
  read: () => AsyncIterable<Uint8Array>;
};

function dosDateTime(unix: number): { time: number; date: number } {
  const d = new Date(unix * 1000);
  const year = Math.max(1980, d.getFullYear());
  return {
    time: (d.getHours() << 11) | (d.getMinutes() << 5) | (d.getSeconds() >> 1),
    date: ((year - 1980) << 9) | ((d.getMonth() + 1) << 5) | d.getDate(),
  };
}

function u16(v: number): Uint8Array { const b = new Uint8Array(2); b[0] = v & 0xff; b[1] = (v >>> 8) & 0xff; return b; }
function u32(v: number): Uint8Array { const b = new Uint8Array(4); b[0] = v & 0xff; b[1] = (v >>> 8) & 0xff; b[2] = (v >>> 16) & 0xff; b[3] = (v >>> 24) & 0xff; return b; }
function u64(v: number): Uint8Array {
  const b = new Uint8Array(8);
  let x = v;
  for (let i = 0; i < 8; i++) { b[i] = x & 0xff; x = Math.floor(x / 256); }
  return b;
}

function concat(parts: Uint8Array[]): Uint8Array {
  let len = 0;
  for (const p of parts) len += p.length;
  const out = new Uint8Array(len);
  let off = 0;
  for (const p of parts) { out.set(p, off); off += p.length; }
  return out;
}

async function* deflateSource(src: AsyncIterable<Uint8Array>): AsyncGenerator<Uint8Array> {
  // Loaded on first use: most archives are stored, and this keeps boot memory down.
  const [{ createDeflateRaw }, { Readable }] = await Promise.all([import("node:zlib"), import("node:stream")]);
  const stream = Readable.from(src as any, { objectMode: false }).pipe(createDeflateRaw({ level: 6 }));
  for await (const chunk of stream) yield chunk as Uint8Array;
}

type CentralRecord = { nameBytes: Uint8Array; method: number; crc: number; csize: number; usize: number; offset: number; time: number; date: number; zip64: boolean };

async function* generate(entries: AsyncIterable<ZipEntry>): AsyncGenerator<Uint8Array> {
  let offset = 0;
  const central: CentralRecord[] = [];

  for await (const entry of entries) {
    const nameBytes = new TextEncoder().encode(entry.name);
    const method = entry.compress ? 8 : 0;
    const { time, date } = dosDateTime(entry.mtime ?? Math.floor(Date.now() / 1000));
    const zip64 = entry.size >= 0xffffffff;
    const flags = 0x0808; // data descriptor + UTF-8 names
    const versionNeeded = zip64 ? 45 : 20;

    const local = concat([
      u32(0x04034b50), u16(versionNeeded), u16(flags), u16(method), u16(time), u16(date),
      u32(0), u32(0), u32(0), u16(nameBytes.length), u16(0),
    ]);
    yield local;
    yield nameBytes;
    const entryOffset = offset;
    offset += local.length + nameBytes.length;

    const crc = new Crc32();
    let csize = 0;
    let usize = 0;
    const raw = async function* () {
      for await (const chunk of entry.read()) {
        crc.update(chunk);
        usize += chunk.length;
        yield chunk;
      }
    };
    const source = method === 8 ? deflateSource(raw()) : raw();
    for await (const chunk of source) {
      if (chunk.length === 0) continue;
      csize += chunk.length;
      yield chunk;
    }
    const descriptor = zip64
      ? concat([u32(0x08074b50), u32(crc.value), u64(csize), u64(usize)])
      : concat([u32(0x08074b50), u32(crc.value), u32(csize), u32(usize)]);
    yield descriptor;
    offset += csize + descriptor.length;

    central.push({ nameBytes, method, crc: crc.value, csize, usize, offset: entryOffset, time, date, zip64 });
  }

  const centralStart = offset;
  const centralChunks: Uint8Array[] = [];
  for (const r of central) {
    const needZip64Extra = r.zip64 || r.offset >= 0xffffffff || r.csize >= 0xffffffff || r.usize >= 0xffffffff;
    const extra = needZip64Extra
      ? concat([u16(0x0001), u16(24), u64(r.usize), u64(r.csize), u64(r.offset)])
      : new Uint8Array(0);
    const header = concat([
      u32(0x02014b50), u16(needZip64Extra ? 45 : 20), u16(needZip64Extra ? 45 : 20), u16(0x0808), u16(r.method),
      u16(r.time), u16(r.date), u32(r.crc),
      u32(needZip64Extra ? 0xffffffff : r.csize), u32(needZip64Extra ? 0xffffffff : r.usize),
      u16(r.nameBytes.length), u16(extra.length), u16(0), u16(0), u16(0), u32(0),
      u32(needZip64Extra ? 0xffffffff : r.offset),
    ]);
    centralChunks.push(header, r.nameBytes, extra);
    offset += header.length + r.nameBytes.length + extra.length;
  }
  for (const c of centralChunks) yield c;
  const centralSize = offset - centralStart;

  const count = central.length;
  const needsZip64Eocd = count >= 0xffff || centralStart >= 0xffffffff || centralSize >= 0xffffffff;
  if (needsZip64Eocd) {
    const z64 = concat([
      u32(0x06064b50), u64(44), u16(45), u16(45), u32(0), u32(0),
      u64(count), u64(count), u64(centralSize), u64(centralStart),
    ]);
    const locator = concat([u32(0x07064b50), u32(0), u64(offset), u32(1)]);
    yield z64;
    yield locator;
    offset += z64.length + locator.length;
  }
  yield concat([
    u32(0x06054b50), u16(0), u16(0),
    u16(needsZip64Eocd ? 0xffff : count), u16(needsZip64Eocd ? 0xffff : count),
    u32(needsZip64Eocd ? 0xffffffff : centralSize), u32(needsZip64Eocd ? 0xffffffff : centralStart), u16(0),
  ]);
}

/** Accepts a plain generator or an async one: callers hand in both. */
export type ZipEntries = Iterable<ZipEntry> | AsyncIterable<ZipEntry>;

async function* asAsync(entries: ZipEntries): AsyncGenerator<ZipEntry> {
  if (entries && typeof (entries as AsyncIterable<ZipEntry>)[Symbol.asyncIterator] === "function") {
    yield* entries as AsyncIterable<ZipEntry>;
  } else {
    yield* entries as Iterable<ZipEntry>;
  }
}

/** Pull-based stream with one chunk in flight, so memory stays flat for any archive size. */
export function zipStream(entries: ZipEntries): ReadableStream<Uint8Array> {
  const it = generate(asAsync(entries))[Symbol.asyncIterator]();
  return new ReadableStream<Uint8Array>({
    async pull(controller) {
      try {
        const { value, done } = await it.next();
        if (done) { controller.close(); return; }
        controller.enqueue(value);
      } catch (err) {
        controller.error(err);
      }
    },
    cancel() { void it.return?.(undefined); },
  }, { highWaterMark: 1 });
}

/** Write an archive to a file (used by scheduled backups). */
export async function zipToFile(path: string, entries: ZipEntries): Promise<{ bytes: number; entries: number }> {
  const writer = Bun.file(path).writer();
  let bytes = 0, count = 0;
  for await (const chunk of generate(asAsync(entries))) { await writer.write(chunk); bytes += chunk.length; }
  await writer.end();
  count = -1;
  return { bytes, entries: count };
}
