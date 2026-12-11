import { euclideanRhythm } from '../core/euclidean';
import type { TrackConfig, VisualTrackState, VoiceKind } from '../core/types';

/**
 * Pure Web Audio API lookahead scheduler + synthesized percussion/tonal voices.
 * Each track wraps modulo its own `steps` count on a shared 16th-note clock.
 */
export class PolyrhythmEngine {
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private noiseBuffer: AudioBuffer | null = null;

  private isPlaying = false;
  private bpm = 120;
  private masterVolume = 0.85;
  private tracks: TrackConfig[] = [];

  private schedulerTimer: number | null = null;
  private nextNoteTime = 0;
  private startTime = 0;
  private currentTick = 0;
  private lastHitAt: Record<string, number> = {};

  private readonly scheduleAheadTime = 0.12; // seconds
  private readonly lookaheadMs = 25;

  private ensureContext(): AudioContext {
    if (!this.ctx) {
      this.ctx = new AudioContext();
      const compressor = this.ctx.createDynamicsCompressor();
      compressor.threshold.value = -10;
      compressor.knee.value = 12;
      compressor.ratio.value = 4;
      compressor.attack.value = 0.003;
      compressor.release.value = 0.18;

      this.masterGain = this.ctx.createGain();
      this.masterGain.gain.value = this.masterVolume;

      this.masterGain.connect(compressor);
      compressor.connect(this.ctx.destination);
      this.noiseBuffer = this.createNoiseBuffer(this.ctx);
    }
    if (this.ctx.state === 'suspended') {
      void this.ctx.resume();
    }
    return this.ctx;
  }

  private createNoiseBuffer(ctx: AudioContext): AudioBuffer {
    const length = ctx.sampleRate;
    const buffer = ctx.createBuffer(1, length, ctx.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < length; i++) {
      data[i] = Math.random() * 2 - 1;
    }
    return buffer;
  }

  public setTracks(tracks: TrackConfig[]): void {
    this.tracks = tracks;
  }

  public setBpm(bpm: number): void {
    const clamped = Math.max(40, Math.min(240, bpm));
    if (this.isPlaying && this.ctx) {
      // Preserve phase continuity when BPM changes mid-playback
      const now = this.ctx.currentTime;
      const elapsedTicks = (now - this.startTime) * this.stepsPerSecond();
      this.bpm = clamped;
      this.startTime = now - elapsedTicks / this.stepsPerSecond();
    } else {
      this.bpm = clamped;
    }
  }

  public setMasterGain(gain: number): void {
    this.masterVolume = Math.max(0, Math.min(1, gain));
    if (this.masterGain && this.ctx) {
      this.masterGain.gain.setTargetAtTime(this.masterVolume, this.ctx.currentTime, 0.015);
    }
  }

  private stepsPerSecond(): number {
    // 16th-note subdivision: 4 steps per beat
    return (this.bpm / 60) * 4;
  }

  public start(): void {
    if (this.isPlaying) return;
    const ctx = this.ensureContext();
    this.isPlaying = true;
    this.currentTick = 0;
    this.startTime = ctx.currentTime + 0.03;
    this.nextNoteTime = this.startTime;
    this.schedulerTimer = window.setInterval(() => this.scheduler(), this.lookaheadMs);
  }

  public stop(): void {
    this.isPlaying = false;
    if (this.schedulerTimer !== null) {
      window.clearInterval(this.schedulerTimer);
      this.schedulerTimer = null;
    }
  }

  public dispose(): void {
    this.stop();
    if (this.ctx) {
      void this.ctx.close();
      this.ctx = null;
      this.masterGain = null;
      this.noiseBuffer = null;
    }
  }

  public triggerPreview(track: TrackConfig): void {
    const ctx = this.ensureContext();
    this.triggerVoice(ctx, track.voice, track.frequency, track.gain, ctx.currentTime);
    this.lastHitAt[track.id] = performance.now();
  }

  public getVisualState(): {
    isPlaying: boolean;
    tracks: Record<string, VisualTrackState>;
  } {
    const result: Record<string, VisualTrackState> = {};
    if (!this.isPlaying || !this.ctx) {
      for (const t of this.tracks) {
        result[t.id] = {
          continuousStep: 0,
          currentStep: 0,
          lastHitAt: this.lastHitAt[t.id] ?? 0,
        };
      }
      return { isPlaying: false, tracks: result };
    }

    const elapsed = Math.max(0, this.ctx.currentTime - this.startTime);
    const totalSteps = elapsed * this.stepsPerSecond();

    for (const t of this.tracks) {
      const n = Math.max(1, t.steps);
      const continuousStep = totalSteps % n;
      result[t.id] = {
        continuousStep,
        currentStep: Math.floor(continuousStep) % n,
        lastHitAt: this.lastHitAt[t.id] ?? 0,
      };
    }

    return { isPlaying: true, tracks: result };
  }

  private scheduler(): void {
    if (!this.ctx || !this.isPlaying) return;
    const stepDuration = 1 / this.stepsPerSecond();

    while (this.nextNoteTime < this.ctx.currentTime + this.scheduleAheadTime) {
      this.scheduleTick(this.currentTick, this.nextNoteTime);
      this.nextNoteTime += stepDuration;
      this.currentTick += 1;
    }
  }

  private scheduleTick(tick: number, time: number): void {
    if (!this.ctx) return;
    const hasSolo = this.tracks.some((t) => t.solo);

    for (const track of this.tracks) {
      if (track.muted) continue;
      if (hasSolo && !track.solo) continue;
      if (track.steps <= 0 || track.pulses <= 0) continue;

      const pattern = euclideanRhythm(track.pulses, track.steps, track.rotation);
      const stepIdx = tick % track.steps;
      if (!pattern[stepIdx]) continue;
      if (track.probability < 1 && Math.random() > track.probability) continue;

      this.triggerVoice(this.ctx, track.voice, track.frequency, track.gain, time);

      const delayMs = Math.max(0, (time - this.ctx.currentTime) * 1000);
      window.setTimeout(() => {
        if (this.isPlaying) {
          this.lastHitAt[track.id] = performance.now();
        }
      }, delayMs);
    }
  }

  private triggerVoice(
    ctx: AudioContext,
    voice: VoiceKind,
    frequency: number,
    gain: number,
    time: number,
  ): void {
    if (!this.masterGain) return;
    const vel = Math.max(0.001, Math.min(1, gain));

    switch (voice) {
      case 'kick': {
        const osc = ctx.createOscillator();
        const env = ctx.createGain();
        osc.type = 'sine';
        const base = Math.max(35, Math.min(120, frequency));
        osc.frequency.setValueAtTime(base * 2.8, time);
        osc.frequency.exponentialRampToValueAtTime(base, time + 0.045);
        osc.frequency.exponentialRampToValueAtTime(Math.max(28, base * 0.65), time + 0.24);

        env.gain.setValueAtTime(vel, time);
        env.gain.exponentialRampToValueAtTime(0.001, time + 0.28);

        osc.connect(env);
        env.connect(this.masterGain);
        osc.start(time);
        osc.stop(time + 0.3);
        break;
      }

      case 'snare': {
        // Noise burst
        if (this.noiseBuffer) {
          const src = ctx.createBufferSource();
          src.buffer = this.noiseBuffer;
          const filter = ctx.createBiquadFilter();
          filter.type = 'bandpass';
          filter.frequency.setValueAtTime(1800, time);
          filter.Q.value = 0.8;
          const env = ctx.createGain();
          env.gain.setValueAtTime(vel * 0.7, time);
          env.gain.exponentialRampToValueAtTime(0.001, time + 0.16);
          src.connect(filter);
          filter.connect(env);
          env.connect(this.masterGain);
          src.start(time);
          src.stop(time + 0.18);
        }
        // Body tone
        const osc = ctx.createOscillator();
        const env = ctx.createGain();
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(Math.max(120, frequency), time);
        osc.frequency.exponentialRampToValueAtTime(95, time + 0.08);
        env.gain.setValueAtTime(vel * 0.55, time);
        env.gain.exponentialRampToValueAtTime(0.001, time + 0.1);
        osc.connect(env);
        env.connect(this.masterGain);
        osc.start(time);
        osc.stop(time + 0.11);
        break;
      }

      case 'hat': {
        if (!this.noiseBuffer) break;
        const src = ctx.createBufferSource();
        src.buffer = this.noiseBuffer;
        const hp = ctx.createBiquadFilter();
        hp.type = 'highpass';
        hp.frequency.setValueAtTime(Math.max(3000, frequency), time);
        const env = ctx.createGain();
        env.gain.setValueAtTime(vel * 0.45, time);
        env.gain.exponentialRampToValueAtTime(0.001, time + 0.055);
        src.connect(hp);
        hp.connect(env);
        env.connect(this.masterGain);
        src.start(time);
        src.stop(time + 0.065);
        break;
      }

      case 'pluck': {
        const osc = ctx.createOscillator();
        const filter = ctx.createBiquadFilter();
        const env = ctx.createGain();
        osc.type = 'sawtooth';
        osc.frequency.setValueAtTime(frequency, time);

        filter.type = 'lowpass';
        filter.frequency.setValueAtTime(frequency * 6, time);
        filter.frequency.exponentialRampToValueAtTime(Math.max(180, frequency * 1.2), time + 0.18);
        filter.Q.value = 3;

        env.gain.setValueAtTime(vel * 0.5, time);
        env.gain.exponentialRampToValueAtTime(0.001, time + 0.22);

        osc.connect(filter);
        filter.connect(env);
        env.connect(this.masterGain);
        osc.start(time);
        osc.stop(time + 0.24);
        break;
      }

      case 'bass': {
        const osc = ctx.createOscillator();
        const sub = ctx.createOscillator();
        const filter = ctx.createBiquadFilter();
        const env = ctx.createGain();

        osc.type = 'triangle';
        osc.frequency.setValueAtTime(frequency, time);
        sub.type = 'sine';
        sub.frequency.setValueAtTime(frequency * 0.5, time);

        filter.type = 'lowpass';
        filter.frequency.setValueAtTime(frequency * 4, time);
        filter.frequency.exponentialRampToValueAtTime(frequency * 1.3, time + 0.22);

        env.gain.setValueAtTime(vel * 0.65, time);
        env.gain.exponentialRampToValueAtTime(0.001, time + 0.28);

        osc.connect(filter);
        sub.connect(filter);
        filter.connect(env);
        env.connect(this.masterGain);
        osc.start(time);
        sub.start(time);
        osc.stop(time + 0.3);
        sub.stop(time + 0.3);
        break;
      }

      case 'bell': {
        const carrier = ctx.createOscillator();
        const mod = ctx.createOscillator();
        const modGain = ctx.createGain();
        const env = ctx.createGain();

        carrier.type = 'sine';
        carrier.frequency.setValueAtTime(frequency, time);

        mod.type = 'sine';
        mod.frequency.setValueAtTime(frequency * 2.756, time);
        modGain.gain.setValueAtTime(frequency * 1.4, time);
        modGain.gain.exponentialRampToValueAtTime(1, time + 0.35);

        env.gain.setValueAtTime(vel * 0.4, time);
        env.gain.exponentialRampToValueAtTime(0.001, time + 0.55);

        mod.connect(modGain);
        modGain.connect(carrier.frequency);
        carrier.connect(env);
        env.connect(this.masterGain);

        mod.start(time);
        carrier.start(time);
        mod.stop(time + 0.58);
        carrier.stop(time + 0.58);
        break;
      }
    }
  }
}
