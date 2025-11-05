import { greet } from '../../pkg/nodejs/wasm_crate';

/* 
The pkg/nodejs/wasm_crate.js is in CommonJS style and has already initialized WASM when the module is loaded, so it does not provide a default export for initialization;
Therefore, the greet should be used as a named export, and init() does not need to be called.
*/

console.log(greet("Wasm from Node.js"))