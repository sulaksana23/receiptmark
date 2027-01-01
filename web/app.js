import { load, SVG, ESCPOS } from './engine.js';

const $ = id => document.getElementById(id);
const editor = $('source'), preview = $('preview'), errorBox = $('error'), status = $('status');
let render, logo = new Uint8Array(), svgText = '', previewUrl = '';

// Share links keep the whole receipt after the #, which is never sent to a server.
const encode = text => btoa(String.fromCharCode(...new TextEncoder().encode(text))).replace(/\+/g, '-').replace(/\//g, '_').replaceAll('=', '');
const decode = data => new TextDecoder().decode(Uint8Array.from(atob(data.replace(/-/g, '+').replace(/_/g, '/')), c => c.charCodeAt(0)));
const columns = () => Number($('paper').value);

function say(message) {
    status.textContent = message;
    clearTimeout(say.timer);
    say.timer = setTimeout(() => { status.textContent = ''; }, 4000);
}

// Only your own typing is saved, so opening a shared link keeps your draft.
function save() {
    localStorage.setItem('receipt', editor.value);
    localStorage.setItem('paper', columns() === 48 ? '48' : '32');
}

function update() {
    try {
        svgText = new TextDecoder().decode(render(editor.value, columns(), SVG, logo));
    } catch (error) {
        errorBox.textContent = error.message;
        errorBox.hidden = false;
        return;
    }
    errorBox.hidden = true;
    // An <img> never runs script, whatever a shared receipt contains.
    URL.revokeObjectURL(previewUrl);
    previewUrl = URL.createObjectURL(new Blob([svgText], { type: 'image/svg+xml' }));
    preview.src = previewUrl;
}

function download(name, blob) {
    const link = Object.assign(document.createElement('a'), { href: URL.createObjectURL(blob), download: name });
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

const commands = () => render(editor.value, columns(), ESCPOS, logo);

async function printSerial(bytes) {
    const port = await navigator.serial.requestPort();
    await port.open({ baudRate: 9600 });
    const writer = port.writable.getWriter();
    try {
        await writer.write(bytes);
    } finally {
        writer.releaseLock();
        await port.close();
    }
}

async function printUsb(bytes) {
    const device = await navigator.usb.requestDevice({ filters: [{ classCode: 7 }] });
    await device.open();
    try {
        if (!device.configuration) await device.selectConfiguration(1);
        for (const face of device.configuration.interfaces) {
            const out = face.alternate.endpoints.find(e => e.direction === 'out' && e.type === 'bulk');
            if (face.alternate.interfaceClass !== 7 || !out) continue;
            await device.claimInterface(face.interfaceNumber);
            await device.transferOut(out.endpointNumber, bytes);
            return;
        }
        throw new Error('no printer interface found');
    } finally {
        await device.close();
    }
}

async function print(send) {
    try {
        await send(commands());
        say('Sent to the printer');
    } catch (error) {
        if (error.name !== 'NotFoundError') say(`Could not print: ${error.message}`);
    }
}

async function example(name) {
    editor.value = await (await fetch(`examples/${name}.receipt`)).text();
    logo = name === 'restaurant' ? new Uint8Array(await (await fetch('examples/warung.png')).arrayBuffer()) : new Uint8Array();
    $('paper').value = name === 'restaurant' ? '48' : '32';
    update();
}

const edited = () => { save(); update(); };
editor.addEventListener('input', edited);
$('paper').addEventListener('change', edited);
$('example').addEventListener('change', event => { if (event.target.value) example(event.target.value).catch(error => say(`Could not load the example: ${error.message}`)); event.target.value = ''; });
$('logo').addEventListener('change', async event => {
    const file = event.target.files[0];
    if (!file) return;
    logo = new Uint8Array(await file.arrayBuffer());
    if (!editor.value.split('\n').some(line => line.trimStart().startsWith('[logo]'))) editor.value = `[logo] ${file.name}\n${editor.value}`;
    event.target.value = '';
    edited();
});
$('share').addEventListener('click', async () => {
    location.hash = `r=${encode(editor.value)}&w=${columns()}`;
    try {
        await navigator.clipboard.writeText(location.href);
        say('Link copied. A logo is not part of the link.');
    } catch {
        say('Copy the link from the address bar');
    }
});

const saving = action => () => { try { action(); } catch (error) { say(error.message); } };
$('save-svg').addEventListener('click', saving(() => download('receipt.svg', new Blob([svgText], { type: 'image/svg+xml' }))));
$('save-bin').addEventListener('click', saving(() => download('receipt.bin', new Blob([commands()]))));
$('save-png').addEventListener('click', saving(() => {
    const canvas = document.createElement('canvas');
    canvas.width = preview.naturalWidth * 2;
    canvas.height = preview.naturalHeight * 2;
    canvas.getContext('2d').drawImage(preview, 0, 0, canvas.width, canvas.height);
    canvas.toBlob(blob => download('receipt.png', blob));
}));

for (const [id, api, send] of [['print-usb', 'usb', printUsb], ['print-serial', 'serial', printSerial]]) {
    $(id).hidden = !(api in navigator);
    $(id).addEventListener('click', () => { print(send).catch(error => say(error.message)); });
}
$('no-print').hidden = 'usb' in navigator || 'serial' in navigator;

async function start() {
    const { instance } = await WebAssembly.instantiateStreaming(fetch('receiptmark.wasm'), {});
    render = load(instance);
    const shared = new URLSearchParams(location.hash.slice(1));
    try {
        if (shared.has('r')) {
            editor.value = decode(shared.get('r'));
            $('paper').value = shared.get('w') === '48' ? '48' : '32';
            return update();
        }
    } catch {
        say('That link is broken, so here is your last receipt');
    }
    const saved = localStorage.getItem('receipt');
    if (saved === null) return example('coffee');
    editor.value = saved;
    $('paper').value = localStorage.getItem('paper') === '48' ? '48' : '32';
    update();
}

start().catch(error => { errorBox.textContent = `Could not start: ${error.message}`; errorBox.hidden = false; });
