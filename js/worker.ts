import { WorkerMessage, UiMessage } from "./messages";

async function work() {
  const wasm = await import("../pkg/index.js");
  const state = await wasm.init_from_canvas(
    window.document.getElementById("mandelbrot-canvas")! as HTMLCanvasElement,
  );
  self.postMessage("loaded");
  self.onmessage = (message) => {
    let resp = state.poll();
    self.postMessage("a");
  };
}

work();
