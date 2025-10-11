import React, { useCallback, useEffect, useState } from "react";
import { Opaque } from "../pkg/index.js";

type WasmInstance = typeof import("../pkg/index.js");

type WasmState =
  | { t: "Loading" }
  | { t: "Ready"; instance: WasmInstance; state: Opaque };

function useWasm() {
  const [wasmInstance, setWasmInstance] = useState<WasmState>({ t: "Loading" });

  const initialize = useCallback(async () => {
    setWasmInstance({ t: "Loading" });
    const wasm = await import("../pkg/index.js");
    const state = await wasm.init_from_canvas(
      window.document.getElementById("mandelbrot-canvas")! as HTMLCanvasElement,
    );
    setWasmInstance({ t: "Ready", instance: wasm, state });
  }, []);

  return {
    initialize,
    wasmInstance,
  };
}

function App() {
  const { initialize, wasmInstance } = useWasm();

  useEffect(() => {
    initialize();
  }, []);

  switch (wasmInstance.t) {
    case "Loading":
      return <p>Loading...</p>;
    case "Ready":
      wasmInstance.state.render();
      wasmInstance.state.poll();
      return <></>;
  }
}

export default App;
