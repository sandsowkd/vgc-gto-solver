import { useEffect, useState } from 'react';
import { api } from './api';
import type { Catalog, Regulation } from './types';

const regulations = ['m-a', 'm-b', 'm-c', 'm-d'] as const;
const preferenceKey = 'vgc-gto-solver.regulation';

export function isRegulation(value: unknown): value is Regulation {
  return regulations.some((regulation) => regulation === value);
}

export function regulationStorage(key: string, regulation: Regulation) {
  return regulation === 'm-c' ? key : key + '.' + regulation;
}

export function initialRegulation(legacyKey: string): Regulation {
  const query = new URLSearchParams(location.search).get('regulation');
  if (isRegulation(query)) return query;
  try {
    const saved = localStorage.getItem(preferenceKey);
    if (isRegulation(saved)) return saved;
    if (localStorage.getItem(legacyKey)) return 'm-c';
  } catch {
    // The workspace can run without browser storage.
  }
  return 'm-d';
}

export function selectRegulation(regulation: Regulation) {
  const url = new URL(location.href);
  url.searchParams.set('regulation', regulation);
  url.hash = '';
  history.replaceState(null, '', url);
  try {
    localStorage.setItem(preferenceKey, regulation);
  } catch {
    // The URL still records this selection.
  }
}

export function catalogPath(path: 'catalog' | 'validate', regulation: Regulation) {
  return path + '?regulation=' + regulation;
}

export function useRegulationCatalog(regulation: Regulation) {
  const [cat, setCat] = useState<Catalog | null>(null);
  const [failure, setFailure] = useState<{ regulation: Regulation; message: string }>();
  useEffect(() => {
    const controller = new AbortController();
    setFailure(undefined);
    api<Catalog>(catalogPath('catalog', regulation), undefined, controller.signal)
      .then((result) => {
        if (!controller.signal.aborted) setCat(result);
      })
      .catch((e: Error) => {
        if (!controller.signal.aborted) setFailure({ regulation, message: e.message });
      });
    return () => controller.abort();
  }, [regulation]);
  return {
    cat: cat?.regulation === regulation ? cat : null,
    error: failure?.regulation === regulation ? failure.message : '',
  };
}

export function RegulationSelect({
  regulation,
  onChange,
}: {
  regulation: Regulation;
  onChange: (regulation: Regulation) => void;
}) {
  return (
    <label className="regulation-picker">
      <span>Regulation</span>
      <select
        aria-label="Regulation"
        value={regulation}
        onChange={(event) => {
          if (isRegulation(event.target.value)) onChange(event.target.value);
        }}
      >
        {[...regulations].reverse().map((value) => (
          <option value={value} key={value}>
            {value.toUpperCase()}
          </option>
        ))}
      </select>
    </label>
  );
}
