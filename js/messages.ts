export interface MessageWorker extends Omit<Worker, "postMessage"> {
  postMessage(command: WorkerMessage): void;
}

export type WorkerMessage = { tag: "Loading" } | { tag: "Loading1" };

export type UiMessage = { tag: "Loading" } | { tag: "Loading1" };
