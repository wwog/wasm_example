import init, { greet } from '../../../pkg/web/wasm_crate';

init()

export function setupCallWasm(element: HTMLButtonElement) {
  const callWasm = () => {
    const result = greet('world')
    console.log(result)
    element.innerHTML = `wasm result: ${result}`
  }
  element.addEventListener('click', () => callWasm())
}
