import React, { useCallback, useEffect, useState } from "react";

type WasmInstance = typeof import("../pkg/index.js");

function useWasm() {
  const [wasmInstance, setWasmInstance] = useState<
    { t: "loading" }
    | { t: "ready", instance: WasmInstance }
  >({ t: "loading" });
  const initialize = useCallback(async () => {
    setWasmInstance({ t: "loading" })
    const wasm = await import("../pkg/index.js");
    setWasmInstance({ t: "ready", instance: wasm });
  }, []);

  return {
    initialize,
    wasmInstance,
  };
}

async function App() {
  // const { wasmEngine } = useEngines()
  const { initialize, wasmInstance } = useWasm();

  useEffect(() => {
    async function loadWasm() {
      await initialize();
    }
    loadWasm();
  }, []);

  switch (wasmInstance.t) {
    case "loading":
    case "ready":
  }
  if (wasmInstance.t === 'loading') {
    return <p>Loading wasm.</p>;
  } else if (wasmInstance.t === 'ready') {
    // let state = await wasmInstance.instance.init_from_canvas(window.document.getElementById("mandelbrot-canvas")! as HTMLCanvasElement);
    // state.render();
    return (
    	<>
        <p>You have 1 new message in your console.</p>
        <canvas className="mandelbrot-canvas" />
      </>
    );
  }

  return <div></div>;
}

export default App;
