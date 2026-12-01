import type { Board, Checkpoint, Config, Progress, SearchResult } from './types';

export async function api<T>(path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
  const r = await fetch(`${import.meta.env.BASE_URL}api/${path}`, {
    method: body === undefined ? 'GET' : 'POST',
    headers: body === undefined ? {} : { 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
    signal,
  });
  const text = await r.text();
  let v;
  try {
    v = JSON.parse(text);
  } catch {
    throw new Error(text || `HTTP ${r.status}`);
  }
  if (!r.ok) throw new Error(v.error?.message || `HTTP ${r.status}`);
  return v as T;
}

export async function solveStream(
  body: { board: Board; config: Config; anytime?: boolean },
  signal: AbortSignal,
  onProgress: (progress: Progress) => void,
  onCheckpoint?: (checkpoint: Checkpoint) => void,
): Promise<SearchResult> {
  const response = await fetch(`${import.meta.env.BASE_URL}api/solve-stream`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'VGC-Result-Format': 'display-v1' },
    body: JSON.stringify(body),
    signal,
  });
  if (!response.ok) {
    const text = await response.text();
    let message = text;
    try {
      message = JSON.parse(text).error?.message || text;
    } catch {
      // Validation and upstream errors can use plain text.
    }
    throw new Error(message || `HTTP ${response.status}`);
  }
  if (!response.body) throw new Error('The solver returned no response.');
  const reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
  const fragments: string[] = [];
  let trailingNewline = '';
  try {
    while (true) {
      const { value, done } = await reader.read();
      if (done) throw new Error('The solver connection closed before returning a result.');
      // Keep frame fragments until a delimiter arrives. A large result can span
      // many reads, and only a trailing newline can start a split delimiter.
      const records = (trailingNewline + value).split('\n\n');
      const tail = records.pop() ?? '';
      trailingNewline = tail.endsWith('\n') ? '\n' : '';
      for (const fragment of records) {
        fragments.push(fragment);
        const record = fragments.join('');
        fragments.length = 0;
        if (!record.startsWith('data: ')) continue;
        const event = JSON.parse(record.slice(6)) as {
          progress?: Progress;
          checkpoint?: Checkpoint;
          result?: SearchResult;
          error?: string;
        };
        if (event.error) throw new Error(event.error);
        if (event.result) return event.result;
        if (event.progress) onProgress(event.progress);
        if (event.checkpoint) onCheckpoint?.(event.checkpoint);
      }
      const fragment = trailingNewline ? tail.slice(0, -1) : tail;
      if (fragment) fragments.push(fragment);
    }
  } finally {
    await reader.cancel().catch(() => {});
    reader.releaseLock();
  }
}
