import { useCallback, useEffect, useRef, useState } from 'react';
import { PolyrhythmEngine } from './audio/synthEngine';
import { RingVisualizer } from './components/RingVisualizer';
import { TrackCard } from './components/TrackCard';
import { PRESETS } from './core/presets';
import type { Preset, TrackConfig } from './core/types';

const PALETTE = [
  '#f59e0b',
  '#ef4444',
  '#06b6d4',
  '#a855f7',
  '#10b981',
  '#3b82f6',
  '#ec4899',
  '#84cc16',
];

function cloneTracks(tracks: TrackConfig[]): TrackConfig[] {
  return tracks.map((t) => ({ ...t }));
}

export default function App() {
  const initialPreset = PRESETS[0];
  const engineRef = useRef<PolyrhythmEngine | null>(null);
  if (!engineRef.current) {
    engineRef.current = new PolyrhythmEngine();
  }
  const engine = engineRef.current;

  const [activePresetId, setActivePresetId] = useState<string>(initialPreset.id);
  const [tracks, setTracks] = useState<TrackConfig[]>(() => cloneTracks(initialPreset.tracks));
  const [bpm, setBpm] = useState<number>(initialPreset.bpm);
  const [masterGain, setMasterGain] = useState<number>(0.85);
  const [isPlaying, setIsPlaying] = useState<boolean>(false);
  const [selectedTrackId, setSelectedTrackId] = useState<string | null>(
    initialPreset.tracks[0]?.id ?? null,
  );

  useEffect(() => {
    engine.setTracks(tracks);
  }, [engine, tracks]);

  useEffect(() => {
    engine.setBpm(bpm);
  }, [engine, bpm]);

  useEffect(() => {
    engine.setMasterGain(masterGain);
  }, [engine, masterGain]);

  useEffect(() => {
    return () => {
      engine.dispose();
    };
  }, [engine]);

  const togglePlay = useCallback(() => {
    setIsPlaying((prev) => {
      if (prev) {
        engine.stop();
        return false;
      }
      engine.start();
      return true;
    });
  }, [engine]);

  const loadPreset = useCallback((preset: Preset) => {
    setActivePresetId(preset.id);
    const cloned = cloneTracks(preset.tracks);
    setTracks(cloned);
    setBpm(preset.bpm);
    setSelectedTrackId(cloned[0]?.id ?? null);
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.repeat) return;
      const target = e.target as HTMLElement | null;
      const tag = target?.tagName;
      if (tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA') return;

      if (e.code === 'Space') {
        e.preventDefault();
        togglePlay();
      } else if (e.key >= '1' && e.key <= '9') {
        const idx = Number(e.key) - 1;
        if (PRESETS[idx]) {
          loadPreset(PRESETS[idx]);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [togglePlay, loadPreset]);

  const updateTrack = (id: string, patch: Partial<TrackConfig>) => {
    setTracks((prev) => prev.map((t) => (t.id === id ? { ...t, ...patch } : t)));
  };

  const removeTrack = (id: string) => {
    setTracks((prev) => {
      if (prev.length <= 1) return prev;
      const next = prev.filter((t) => t.id !== id);
      if (selectedTrackId === id) {
        setSelectedTrackId(next[0]?.id ?? null);
      }
      return next;
    });
  };

  const addTrack = () => {
    if (tracks.length >= 8) return;
    const usedColors = new Set(tracks.map((t) => t.color));
    const color = PALETTE.find((c) => !usedColors.has(c)) ?? PALETTE[tracks.length % PALETTE.length];
    const id = `t-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    const newTrack: TrackConfig = {
      id,
      name: `Track ${tracks.length + 1}`,
      steps: 12,
      pulses: 5,
      rotation: 0,
      voice: 'pluck',
      frequency: 392,
      probability: 1,
      gain: 0.55,
      muted: false,
      solo: false,
      color,
    };
    setTracks((prev) => [...prev, newTrack]);
    setSelectedTrackId(id);
  };

  const activePreset = PRESETS.find((p) => p.id === activePresetId);

  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-100">
      <div className="mx-auto max-w-6xl px-4 py-6 sm:px-6">
        {/* Top Transport & Presets Bar */}
        <header className="flex flex-wrap items-center justify-between gap-4 rounded-2xl border border-zinc-800/90 bg-zinc-900/60 px-4 py-3.5 backdrop-blur">
          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={togglePlay}
              className={`flex h-10 min-w-[96px] items-center justify-center gap-2 rounded-xl px-4 text-sm font-semibold transition-colors ${
                isPlaying
                  ? 'bg-amber-500 text-zinc-950 hover:bg-amber-400'
                  : 'bg-zinc-100 text-zinc-950 hover:bg-white'
              }`}
            >
              <span>{isPlaying ? '■ Stop' : '▶ Play'}</span>
            </button>

            <div className="flex items-center gap-2 rounded-xl border border-zinc-800 bg-zinc-950/70 px-3 py-1.5">
              <span className="text-xs font-medium text-zinc-400">BPM</span>
              <input
                type="range"
                min={40}
                max={240}
                value={bpm}
                onChange={(e) => setBpm(Number(e.target.value))}
                aria-label="Tempo BPM"
                className="w-24 accent-amber-500"
              />
              <input
                type="number"
                min={40}
                max={240}
                value={bpm}
                onChange={(e) => {
                  const v = Number(e.target.value);
                  if (!Number.isNaN(v)) setBpm(Math.max(40, Math.min(240, v)));
                }}
                aria-label="Tempo BPM numeric"
                className="w-12 bg-transparent text-right font-mono text-sm text-zinc-100 outline-none"
              />
            </div>

            <div className="hidden items-center gap-2 rounded-xl border border-zinc-800 bg-zinc-950/70 px-3 py-1.5 sm:flex">
              <span className="text-xs font-medium text-zinc-400">Master</span>
              <input
                type="range"
                min={0}
                max={100}
                value={Math.round(masterGain * 100)}
                onChange={(e) => setMasterGain(Number(e.target.value) / 100)}
                aria-label="Master volume"
                className="w-20 accent-amber-500"
              />
              <span className="w-8 text-right font-mono text-xs text-zinc-300">
                {Math.round(masterGain * 100)}%
              </span>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {PRESETS.map((preset, i) => (
              <button
                key={preset.id}
                type="button"
                onClick={() => loadPreset(preset)}
                className={`rounded-lg border px-2.5 py-1.5 text-xs font-medium transition-colors ${
                  activePresetId === preset.id
                    ? 'border-amber-500/60 bg-amber-500/15 text-amber-300'
                    : 'border-zinc-800 bg-zinc-950/60 text-zinc-400 hover:border-zinc-700 hover:text-zinc-200'
                }`}
              >
                <span className="mr-1 font-mono text-[10px] opacity-60">{i + 1}</span>
                {preset.name}
              </button>
            ))}
          </div>
        </header>

        {/* Main Workspace */}
        <main className="mt-6 grid grid-cols-1 gap-6 lg:grid-cols-[minmax(360px,460px)_1fr]">
          {/* Left: Ring Visualizer */}
          <section className="flex flex-col items-center justify-between rounded-2xl border border-zinc-800/80 bg-zinc-900/40 p-5">
            <div className="w-full text-center">
              <h1 className="text-sm font-semibold tracking-wide text-zinc-200">
                Euclidean Polyrhythm Sequencer
              </h1>
              {activePreset && (
                <p className="mt-1 text-xs text-zinc-400">{activePreset.description}</p>
              )}
            </div>

            <div className="my-4 w-full">
              <RingVisualizer
                tracks={tracks}
                engine={engine}
                isPlaying={isPlaying}
                bpm={bpm}
                selectedTrackId={selectedTrackId}
                onSelectTrack={setSelectedTrackId}
                onTogglePlay={togglePlay}
              />
            </div>

            <div className="flex w-full items-center justify-between border-t border-zinc-800/80 pt-3 text-[11px] text-zinc-500">
              <span>Space: Play / Stop</span>
              <span>1–3: Presets • Click ring to select</span>
            </div>
          </section>

          {/* Right: Track Controls */}
          <section className="flex flex-col gap-3">
            <div className="flex items-center justify-between px-1">
              <h2 className="text-xs font-semibold uppercase tracking-wider text-zinc-400">
                Tracks ({tracks.length}/8)
              </h2>
              <button
                type="button"
                onClick={addTrack}
                disabled={tracks.length >= 8}
                className="rounded-lg border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-xs font-medium text-zinc-200 transition-colors hover:border-amber-500/60 hover:text-amber-300 disabled:cursor-not-allowed disabled:opacity-40"
              >
                + Add Track
              </button>
            </div>

            <div className="flex flex-col gap-3">
              {tracks.map((track) => (
                <TrackCard
                  key={track.id}
                  track={track}
                  isSelected={track.id === selectedTrackId}
                  canRemove={tracks.length > 1}
                  onSelect={() => setSelectedTrackId(track.id)}
                  onChange={(patch) => updateTrack(track.id, patch)}
                  onPreview={() => engine.triggerPreview(track)}
                  onRemove={() => removeTrack(track.id)}
                />
              ))}
            </div>
          </section>
        </main>
      </div>
    </div>
  );
}
