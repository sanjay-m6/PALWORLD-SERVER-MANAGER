import { describe, it, expect } from 'vitest';
import { formatUptime, formatBytes, getStatusColor } from './tauri';

describe('formatUptime', () => {
  it('returns an em dash for null/undefined', () => {
    expect(formatUptime(null)).toBe('—');
    expect(formatUptime(undefined)).toBe('—');
  });

  it('returns an em dash for negative values', () => {
    expect(formatUptime(-5)).toBe('—');
  });

  it('formats zero seconds explicitly', () => {
    expect(formatUptime(0)).toBe('0s');
  });

  it('formats seconds-only durations', () => {
    expect(formatUptime(45)).toBe('45s');
  });

  it('formats minutes and seconds', () => {
    expect(formatUptime(125)).toBe('2m 5s');
  });

  it('formats hours, minutes, and seconds', () => {
    expect(formatUptime(3725)).toBe('1h 2m 5s');
  });

  it('formats days, hours, and minutes (drops seconds at day granularity)', () => {
    expect(formatUptime(90061)).toBe('1d 1h 1m');
  });
});

describe('formatBytes', () => {
  it('formats zero explicitly', () => {
    expect(formatBytes(0)).toBe('0 B');
  });

  it('formats bytes below 1KB as B', () => {
    expect(formatBytes(512)).toBe('512 B');
  });

  it('formats kilobytes', () => {
    expect(formatBytes(2048)).toBe('2 KB');
  });

  it('formats megabytes with one decimal place', () => {
    expect(formatBytes(1.5 * 1024 * 1024)).toBe('1.5 MB');
  });

  it('formats gigabytes', () => {
    expect(formatBytes(3 * 1024 * 1024 * 1024)).toBe('3 GB');
  });
});

describe('getStatusColor', () => {
  it('maps running and online to status-online', () => {
    expect(getStatusColor('running')).toBe('status-online');
    expect(getStatusColor('online')).toBe('status-online');
  });

  it('maps starting to status-starting', () => {
    expect(getStatusColor('starting')).toBe('status-starting');
  });

  it('maps stopping, restarting, and updating to status-stopping', () => {
    expect(getStatusColor('stopping')).toBe('status-stopping');
    expect(getStatusColor('restarting')).toBe('status-stopping');
    expect(getStatusColor('updating')).toBe('status-stopping');
  });

  it('maps crashed to status-error', () => {
    expect(getStatusColor('crashed')).toBe('status-error');
  });

  it('maps stopped (and anything else) to status-offline', () => {
    expect(getStatusColor('stopped')).toBe('status-offline');
  });
});
