import { useEffect, useState } from 'react';
import { euclideanRhythm } from '../core/euclidean';
import type { TrackConfig, VisualTrackState } from '../core/types';
import type { PolyrhythmEngine } from '../audio/synthEngine';

interface RingVisualizerProps {
  tracks: TrackConfig[];
  engine: PolyrhythmEngine;
  isPlaying: boolean;
  bpm: number;
  selectedTrackId: string | null;
  onSelectTrack: (id: string) => void;
  onTogglePlay: () => void;
}

const SIZE = 440;
const CENTER = SIZE / 2;
const MIN_RADIUS = 56;
const MAX_RADIUS = 192;
const HIT_DECAY_MS = 240;

function polarToCartesian(radius: number, angleRad: number): { x: number; y: number } {
  // 0 rad at 12 o'clock, advancing clockwise
  const a = angleRad - Math.PI / 2;
  return {
    x: CENTER + radius * Math.cos(a),
    y: CENTER + radius * Math.sin(a),
  };
}

export function RingVisualizer({
  tracks,
  engine,
  isPlaying,
  bpm,
  selectedTrackId,
  onSelectTrack,
  onTogglePlay,
}: RingVisualizerProps) {
  const [visual, setVisual] = useState<{
    now: number;
    tracks: Record<string, VisualTrackState>;
  }>(() => ({
    now: performance.now(),
    tracks: engine.getVisualState().tracks,
  }));

  useEffect(() => {
    let rafId = 0;
    let active = true;

    const tick = () => {
      if (!active) return;
      const now = performance.now();
      const state = engine.getVisualState();
      setVisual({ now, tracks: state.tracks });

      const hasRecentHit = Object.values(state.tracks).some(
        (t) => t.lastHitAt > 0 && now - t.lastHitAt < HIT_DECAY_MS + 40,
      );
      if (state.isPlaying || hasRecentHit) {
        rafId = window.requestAnimationFrame(tick);
      }
    };

    rafId = window.requestAnimationFrame(tick);
    return () => {
      active = false;
      window.cancelAnimationFrame(rafId);
    };
  }, [engine, isPlaying, tracks]);

  const hasSolo = tracks.some((t) => t.solo);
  const count = Math.max(1, tracks.length);
  const ringStep = count > 1 ? (MAX_RADIUS - MIN_RADIUS) / (count - 1) : 0;

  return (
    <div className="relative flex items-center justify-center">
      <svg
        viewBox={`0 0 ${SIZE} ${SIZE}`}
        className="w-full max-w-[440px] select-none drop-shadow-[0_0_40px_rgba(0,0,0,0.65)]"
        role="img"
        aria-label="Euclidean polyrhythm ring visualizer"
      >
        <defs>
          <radialGradient id="hub-glow" cx="50%" cy="50%" r="50%">
            <stop offset="0%" stopColor={isPlaying ? '#f59e0b' : '#52525b'} stopOpacity="0.22" />
            <stop offset="100%" stopColor="#09090b" stopOpacity="0" />
          </radialGradient>
        </defs>

        {/* Subtle radial guide crosshairs */}
        <circle cx={CENTER} cy={CENTER} r={MAX_RADIUS + 14} fill="none" stroke="#27272a" strokeWidth="1" strokeDasharray="2 6" />
        <line x1={CENTER} y1={CENTER - MAX_RADIUS - 12} x2={CENTER} y2={CENTER + MAX_RADIUS + 12} stroke="#18181b" strokeWidth="1" />
        <line x1={CENTER - MAX_RADIUS - 12} y1={CENTER} x2={CENTER + MAX_RADIUS + 12} y2={CENTER} stroke="#18181b" strokeWidth="1" />
        <circle cx={CENTER} cy={CENTER} r={68} fill="url(#hub-glow)" />

        {tracks.map((track, idx) => {
          const radius = count === 1 ? (MIN_RADIUS + MAX_RADIUS) / 2 : MIN_RADIUS + idx * ringStep;
          const pattern = euclideanRhythm(track.pulses, track.steps, track.rotation);
          const vState = visual.tracks[track.id];
          const continuousStep = vState?.continuousStep ?? 0;
          const currentStep = vState?.currentStep ?? 0;
          const lastHitAt = vState?.lastHitAt ?? 0;
          const hitAge = lastHitAt > 0 ? visual.now - lastHitAt : HIT_DECAY_MS;
          const hitIntensity = hitAge >= 0 && hitAge < HIT_DECAY_MS ? 1 - hitAge / HIT_DECAY_MS : 0;

          const audible = !track.muted && (!hasSolo || track.solo);
          const isSelected = track.id === selectedTrackId;
          const n = Math.max(1, track.steps);

          const activePoints: { x: number; y: number }[] = [];
          const stepCoords = pattern.map((isPulse, sIdx) => {
            const angle = (sIdx / n) * Math.PI * 2;
            const pt = polarToCartesian(radius, angle);
            if (isPulse) activePoints.push(pt);
            return { ...pt, isPulse, sIdx };
          });

          const polygonPoints = activePoints.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' ');
          const playheadAngle = (continuousStep / n) * Math.PI * 2;
          const playheadPt = polarToCartesian(radius, playheadAngle);

          return (
            <g
              key={track.id}
              className="cursor-pointer transition-opacity duration-200"
              opacity={audible ? 1 : 0.25}
              onClick={() => onSelectTrack(track.id)}
            >
              {/* Base ring */}
              <circle
                cx={CENTER}
                cy={CENTER}
                r={radius}
                fill="none"
                stroke={isSelected ? track.color : '#27272a'}
                strokeOpacity={isSelected ? 0.55 : 0.9}
                strokeWidth={isSelected ? 2 : 1.25}
              />

              {/* Hit flash ring */}
              {hitIntensity > 0 && (
                <circle
                  cx={CENTER}
                  cy={CENTER}
                  r={radius + (1 - hitIntensity) * 5}
                  fill="none"
                  stroke={track.color}
                  strokeOpacity={hitIntensity * 0.65}
                  strokeWidth={2 + hitIntensity * 2}
                />
              )}

              {/* Euclidean polygon connecting active pulses */}
              {activePoints.length >= 2 && (
                <polygon
                  points={polygonPoints}
                  fill={track.color}
                  fillOpacity={0.05 + hitIntensity * 0.12}
                  stroke={track.color}
                  strokeOpacity={0.38 + hitIntensity * 0.45}
                  strokeWidth={1.25}
                  strokeLinejoin="round"
                />
              )}

              {/* Step nodes */}
              {stepCoords.map(({ x, y, isPulse, sIdx }) => {
                const isCurrent = isPlaying && sIdx === currentStep;
                const nodeRadius = isPulse ? (isCurrent ? 5.8 : 4.2) : isCurrent ? 2.8 : 1.8;
                return (
                  <circle
                    key={sIdx}
                    cx={x}
                    cy={y}
                    r={nodeRadius}
                    fill={isPulse ? track.color : '#3f3f46'}
                    stroke={isCurrent ? '#ffffff' : '#09090b'}
                    strokeWidth={isCurrent ? 1.5 : 1}
                    opacity={isPulse ? 1 : 0.65}
                  />
                );
              })}

              {/* Moving playhead */}
              {isPlaying && (
                <circle
                  cx={playheadPt.x}
                  cy={playheadPt.y}
                  r={3.5}
                  fill="#ffffff"
                  stroke={track.color}
                  strokeWidth={1.5}
                />
              )}
            </g>
          );
        })}

        {/* Center Play/Pause Hub */}
        <g onClick={onTogglePlay} className="cursor-pointer">
          <circle
            cx={CENTER}
            cy={CENTER}
            r={34}
            fill="#18181b"
            stroke={isPlaying ? '#f59e0b' : '#3f3f46'}
            strokeWidth={1.5}
          />
          <text
            x={CENTER}
            y={CENTER - 3}
            textAnchor="middle"
            className="fill-zinc-100 text-[15px] font-semibold tabular-nums"
          >
            {bpm}
          </text>
          <text
            x={CENTER}
            y={CENTER + 12}
            textAnchor="middle"
            className="fill-zinc-400 text-[9px] uppercase tracking-widest"
          >
            {isPlaying ? 'BPM • RUN' : 'BPM • IDLE'}
          </text>
        </g>
      </svg>
    </div>
  );
}
