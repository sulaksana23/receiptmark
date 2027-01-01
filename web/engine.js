// Loads the WebAssembly build of the receiptmark library.
export const SVG = 0, TEXT = 1, ESCPOS = 2;

export async function load(bytes) {
    const { instance } = await WebAssembly.instantiate(bytes, {});
    const { memory, alloc, dealloc, render } = instance.exports;

    const copyIn = data => {
        const ptr = alloc(data.length);
        new Uint8Array(memory.buffer, ptr, data.length).set(data);
        return ptr;
    };

    return (source, columns, format, logo = new Uint8Array()) => {
        const text = new TextEncoder().encode(source);
        const textPtr = copyIn(text), logoPtr = copyIn(logo);
        const packed = render(textPtr, text.length, logoPtr, logo.length, columns, format);
        const ptr = Number(packed >> 32n), len = Number(packed & 0xffffffffn);
        const output = new Uint8Array(memory.buffer, ptr, len).slice();
        dealloc(ptr, len);
        dealloc(textPtr, text.length);
        dealloc(logoPtr, logo.length);

        if (output[0] === 1) throw new Error(new TextDecoder().decode(output.subarray(1)));
        return output.subarray(1);
    };
}
