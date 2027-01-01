// Smoke test of the WebAssembly bridge: node web/test.mjs (after web/build.sh).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, SVG, TEXT, ESCPOS } from './engine.js';

const here = new URL('.', import.meta.url);
const read = path => readFileSync(new URL(path, here));
const { instance } = await WebAssembly.instantiate(read('receiptmark.wasm'), {});
const render = load(instance);
const string = bytes => new TextDecoder().decode(bytes);

for (const name of ['coffee', 'laundry', 'restaurant']) {
    assert.match(string(render(read(`examples/${name}.receipt`).toString(), 48, SVG, read('examples/warung.png'))), /^<svg/);
}
assert.match(string(render('Latte | 7.00', 32, TEXT)), /Latte +7\.00/);
assert.deepEqual([...render('Hi', 32, ESCPOS).subarray(0, 2)], [0x1b, 0x40]);
assert.throws(() => render('[nope]', 32, SVG), /line 1: unknown command/);
assert.throws(() => render('[logo] a.png', 32, SVG), /Logo button/);
console.log('playground engine ok');
