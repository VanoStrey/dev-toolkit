import { euclideanRhythm } from '../core/euclidean';
import type { TrackConfig, VoiceKind } from '../core/types';

interface TrackCardProps {
  track: TrackConfig;
  isSelected: boolean;
  canRemove: boolean;
  onSelect: () => void;
  onChange: (patch: Partial<TrackConfig>) => void;
  onPreview: () => void;
  onRemove: () => void;
}

const VOICES: { value: VoiceKind; label: string; defaultFreq: number }[] = [
  { value: 'kick', label: 'Kick', defaultFreq: 55 },
  { value: 'snare', label: 'Snare', defaultFreq: 190 },
  { value: 'hat', label: 'Hat', defaultFreq: 6000 },
  { value: 'pluck', label: 'Pluck', defaultFreq: 330 },
  { value: 'bass', label: 'Bass', defaultFreq: 110 },
  { value: 'bell', label: 'Bell', defaultFreq: 523.25 },
];

export function TrackCard({
  track,
  isSelected,
  canRemove,
  onSelect,
  onChange,
  onPreview,
  onRemove,
}: TrackCardProps) {
  const pattern = euclideanRhythm(track.pulses, track.steps, track.rotation);

  const handleStepsChange = (nextSteps: number) => {
    const clampedSteps = Math.max(1, Math.min(32, nextSteps));
    const clampedPulses = Math.min(track.pulses, clampedSteps);
    const clampedRotation = ((track.rotation % clampedSteps) + clampedSteps) % clampedSteps;
    onChange({
      steps: clampedSteps,
      pulses: clampedPulses,
      rotation: clampedRotation,
    });
  };

  const handleVoiceChange = (voice: VoiceKind) => {
    const preset = VOICES.find((v) => v.value === voice);
    onChange({
      voice,
      frequency: preset ? preset.defaultFreq : track.frequency,
    });
  };

  return (
    <div
      onClick={onSelect}
      className={`rounded-xl border p-3.5 transition-colors ${
        isSelected
          ? 'border-zinc-600 bg-zinc-900/95'
          : 'border-zinc-800/80 bg-zinc-900/50 hover:border-zinc-700'
      }`}
    >
      {/* Header row */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2.5">
          <span
            className="h-3 w-3 shrink-0 rounded-full"
            style={{ backgroundColor: track.color }}
          />
          <input
            type="text"
            value={track.name}
            maxLength={18}
            onChange={(e) => onChange({ name: e.target.value })}
            aria-label="Track name"
            className="w-24 rounded bg-transparent px-1 py-0.5 text-sm font-medium text-zinc-100 outline-none focus:bg-zinc-800"
          />
          <span className="rounded bg-zinc-800/90 px-1.5 py-0.5 font-mono text-[11px] text-zinc-400">
            E({track.pulses},{track.steps})
          </span>
        </div>

        <div className="flex items-center gap-1.5">
          <select
            value={track.voice}
            onChange={(e) => handleVoiceChange(e.target.value as VoiceKind)}
            aria-label="Voice"
            className="rounded-md border border-zinc-700 bg-zinc-950 px-2 py-1 text-xs text-zinc-200 outline-none focus:border-amber-500"
          >
            {VOICES.map((v) => (
              <option key={v.value} value={v.value}>
                {v.label}
              </option>
            ))}
          </select>

          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onPreview();
            }}
            title="Preview sound"
            className="rounded-md border border-zinc-700 bg-zinc-800 px-2 py-1 text-xs font-medium text-zinc-200 hover:bg-zinc-700"
          >
            ▶
          </button>

          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onChange({ muted: !track.muted });
            }}
            title="Mute"
            className={`rounded-md border px-2 py-1 text-xs font-semibold transition-colors ${
              track.muted
                ? 'border-red-500/60 bg-red-500/20 text-red-300'
                : 'border-zinc-700 bg-zinc-900 text-zinc-400 hover:text-zinc-200'
            }`}
          >
            M
          </button>

          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onChange({ solo: !track.solo });
            }}
            title="Solo"
            className={`rounded-md border px-2 py-1 text-xs font-semibold transition-colors ${
              track.solo
                ? 'border-amber-500/60 bg-amber-500/20 text-amber-300'
                : 'border-zinc-700 bg-zinc-900 text-zinc-400 hover:text-zinc-200'
            }`}
          >
            S
          </button>

          {canRemove && (
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                onRemove();
              }}
              title="Remove track"
              aria-label="Remove track"
              className="rounded-md border border-zinc-800 px-2 py-1 text-xs text-zinc-500 hover:border-red-500/40 hover:text-red-400"
            >
              ×
            </button>
          )}
        </div>
      </div>

      {/* Inline pattern strip */}
      <div className="mt-2.5 flex gap-1">
        {pattern.map((active, idx) => (
          <div
            key={idx}
            className="h-1.5 flex-1 rounded-full transition-colors"
            style={{
              backgroundColor: active ? track.color : '#27272a',
              opacity: active ? 0.9 : 0.7,
            }}
          />
        ))}
      </div>

      {/* Parameter controls */}
      <div className="mt-3 grid grid-cols-2 gap-x-4 gap-y-2 sm:grid-cols-3">
        <label className="flex flex-col gap-1 text-[11px] text-zinc-400">
          <span className="flex justify-between">
            <span>Steps</span>
            <span className="font-mono text-zinc-200">{track.steps}</span>
          </span>
          <input
            type="range"
            min={1}
            max={32}
            value={track.steps}
            onChange={(e) => handleStepsChange(Number(e.target.value))}
            className="accent-amber-500"
          />
        </label>

        <label className="flex flex-col gap-1 text-[11px] text-zinc-400">
          <span className="flex justify-between">
            <span>Pulses</span>
            <span className="font-mono text-zinc-200">{track.pulses}</span>
          </span>
          <input
            type="range"
            min={0}
            max={track.steps}
            value={track.pulses}
            onChange={(e) => onChange({ pulses: Number(e.target.value) })}
            className="accent-amber-500"
          />
        </label>

        <label className="flex flex-col gap-1 text-[11px] text-zinc-400">
          <span className="flex justify-between">
            <span>Rotate</span>
            <span className="font-mono text-zinc-200">{track.rotation}</span>
          </span>
          <input
            type="range"
            min={0}
            max={Math.max(0, track.steps - 1)}
            value={track.rotation}
            onChange={(e) => onChange({ rotation: Number(e.target.value) })}
            className="accent-amber-500"
          />
        </label>

        <label className="flex flex-col gap-1 text-[11px] text-zinc-400">
          <span className="flex justify-between">
            <span>Freq</span>
            <span className="font-mono text-zinc-200">{Math.round(track.frequency)} Hz</span>
          </span>
          <input
            type="range"
            min={35}
            max={track.voice === 'hat' ? 10000 : 1200}
            step={track.voice === 'hat' ? 50 : 1}
            value={track.frequency}
            onChange={(e) => onChange({ frequency: Number(e.target.value) })}
            className="accent-amber-500"
          />
        </label>

        <label className="flex flex-col gap-1 text-[11px] text-zinc-400">
          <span className="flex justify-between">
            <span>Prob</span>
            <span className="font-mono text-zinc-200">{Math.round(track.probability * 100)}%</span>
          </span>
          <input
            type="range"
            min={0}
            max={100}
            value={Math.round(track.probability * 100)}
            onChange={(e) => onChange({ probability: Number(e.target.value) / 100 })}
            className="accent-amber-500"
          />
        </label>

        <label className="flex flex-col gap-1 text-[11px] text-zinc-400">
          <span className="flex justify-between">
            <span>Gain</span>
            <span className="font-mono text-zinc-200">{Math.round(track.gain * 100)}%</span>
          </span>
          <input
            type="range"
            min={0}
            max={100}
            value={Math.round(track.gain * 100)}
            onChange={(e) => onChange({ gain: Number(e.target.value) / 100 })}
            className="accent-amber-500"
          />
        </label>
      </div>
    </div>
  );
}
