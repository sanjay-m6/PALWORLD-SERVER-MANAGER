import { describe, it, expect, beforeEach, vi, afterEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { debugStep, debugLog } from './debug';
import { useAppStore } from '../stores/useAppStore';

beforeEach(() => {
  useAppStore.setState({ debugMode: false, serverLogs: {} });
  vi.mocked(invoke).mockClear();
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe('debugStep', () => {
  it('resolves normally and returns the underlying value', async () => {
    await expect(debugStep(1, 'quick step', Promise.resolve('done'))).resolves.toBe('done');
  });

  it('does not enforce any timeout -- a slow-but-successful promise still resolves', async () => {
    // Regression coverage: an earlier version raced every step against a 30s
    // timeout, which turned out to be chasing a debugger artifact rather than a
    // real hang, and risked misfiring on a genuinely slow (but working) operation
    // like a large restore. There must be no cutoff here at all now.
    const slow = new Promise<string>((resolve) => setTimeout(() => resolve('done'), 50));
    await expect(debugStep(1, 'slow step', slow)).resolves.toBe('done');
  });

  it('propagates the underlying promise\'s own rejection', async () => {
    await expect(debugStep(1, 'failing step', Promise.reject(new Error('real failure')))).rejects.toThrow('real failure');
  });

  it('always logs failures to the console and forwards them to the backend log, even when debug mode is off', async () => {
    useAppStore.setState({ debugMode: false });
    const errorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    await expect(debugStep(1, 'failing step', Promise.reject(new Error('boom')))).rejects.toThrow('boom');
    expect(errorSpy).toHaveBeenCalled();
    expect(invoke).toHaveBeenCalledWith('log_frontend_debug', expect.objectContaining({
      message: expect.stringContaining('failing step'),
    }));
  });

  it('logs failures into the calling server\'s Logs tab console even when debug mode is off', async () => {
    useAppStore.setState({ debugMode: false });
    vi.spyOn(console, 'error').mockImplementation(() => {});
    await expect(debugStep(42, 'failing step', Promise.reject(new Error('boom')))).rejects.toThrow('boom');
    const lines = useAppStore.getState().serverLogs[42];
    expect(lines).toHaveLength(1);
    expect(lines[0].level).toBe('error');
    expect(lines[0].message).toContain('failing step');
  });

  it('does not touch any server\'s Logs tab console when serverId is null', async () => {
    useAppStore.setState({ debugMode: true });
    vi.spyOn(console, 'error').mockImplementation(() => {});
    vi.spyOn(console, 'log').mockImplementation(() => {});
    await debugStep(null, 'quiet step', Promise.resolve('ok'));
    expect(useAppStore.getState().serverLogs).toEqual({});
  });

  it('only logs step start/completion (console + backend) when debug mode is on', async () => {
    const logSpy = vi.spyOn(console, 'log').mockImplementation(() => {});

    useAppStore.setState({ debugMode: false });
    await debugStep(1, 'quiet step', Promise.resolve('ok'));
    expect(logSpy).not.toHaveBeenCalled();
    expect(invoke).not.toHaveBeenCalled();

    useAppStore.setState({ debugMode: true });
    await debugStep(1, 'verbose step', Promise.resolve('ok'));
    expect(logSpy).toHaveBeenCalled();
    expect(invoke).toHaveBeenCalledWith('log_frontend_debug', expect.objectContaining({
      message: expect.stringContaining('verbose step'),
    }));
  });

  it('logs step start/completion into the server\'s Logs tab console when debug mode is on', async () => {
    useAppStore.setState({ debugMode: true });
    await debugStep(7, 'verbose step', Promise.resolve('ok'));
    const lines = useAppStore.getState().serverLogs[7];
    expect(lines.length).toBeGreaterThanOrEqual(2);
    expect(lines.some((l) => l.message.includes('starting: verbose step'))).toBe(true);
    expect(lines.some((l) => l.message.includes('completed: verbose step'))).toBe(true);
    expect(lines.every((l) => l.level === 'info')).toBe(true);
  });
});

describe('debugLog', () => {
  it('is a no-op (no console, no backend log, no panel) when debug mode is off', () => {
    useAppStore.setState({ debugMode: false });
    const logSpy = vi.spyOn(console, 'log').mockImplementation(() => {});
    debugLog(1, 'should not appear');
    expect(logSpy).not.toHaveBeenCalled();
    expect(invoke).not.toHaveBeenCalled();
    expect(useAppStore.getState().serverLogs[1]).toBeUndefined();
  });

  it('logs to the console, backend log file, and the server\'s Logs tab console when debug mode is on', () => {
    useAppStore.setState({ debugMode: true });
    const logSpy = vi.spyOn(console, 'log').mockImplementation(() => {});
    debugLog(3, 'should appear');
    expect(logSpy).toHaveBeenCalled();
    expect(invoke).toHaveBeenCalledWith('log_frontend_debug', expect.objectContaining({
      message: expect.stringContaining('should appear'),
    }));
    const lines = useAppStore.getState().serverLogs[3];
    expect(lines).toHaveLength(1);
    expect(lines[0].message).toBe('[DEBUG] should appear');
  });
});
