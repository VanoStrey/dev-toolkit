export type VoiceKind = 'kick' | 'snare' | 'hat' | 'pluck' | 'bass' | 'bell';

export interface TrackConfig {
  id: string;
  name: string;
  /** Total steps in this track's cycle (n in E(k, n)), 1..32 */
  steps: number;
  /** Active pulses in this track's cycle (k in E(k, n)), 0..steps */
  pulses: number;
  /** Circular phase rotation in steps */
  rotation: number;
  voice: VoiceKind;
  /** Base frequency in Hz (used by tonal/percussive voices) */
  frequency: number;
  /** Trigger probability in [0, 1] */
  probability: number;
  /** Track volume in [0, 1] */
  gain: number;
  muted: boolean;
  solo: boolean;
  color: string;
}

export interface Preset {
  id: string;
  name: string;
  bpm: number;
  description: string;
  tracks: TrackConfig[];
}

export interface VisualTrackState {
  /** Continuous fractional step position in [0, track.steps) */
  continuousStep: number;
  /** Discrete current step index */
  currentStep: number;
  /** Timestamp (performance.now()) of the last triggered hit, or 0 */
  lastHitAt: number;
}
