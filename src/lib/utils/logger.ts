/**
 * Structured context accepted by frontend logs.
 *
 * WebView logs support local diagnostics without a remote collection SDK. The shared logger provides stable module
 * names, recursively redacts credentials, and serializes Error objects consistently across WebView implementations.
 */
export type LogContext = Record<string, unknown>;

const SENSITIVE_FIELD_PATTERN = /(api[-_]?key|authorization|password|secret|token|credential)/i;
const MAX_LOG_DEPTH = 4;
const MAX_COLLECTION_ITEMS = 50;

function sanitizeValue(value: unknown, seen: WeakSet<object>, depth: number): unknown {
  if (value instanceof Error) {
    return { name: value.name, message: value.message };
  }
  if (value === null || typeof value !== 'object') {
    return value;
  }
  if (seen.has(value)) {
    return '[Circular]';
  }
  if (depth >= MAX_LOG_DEPTH) {
    return '[MaxDepth]';
  }

  seen.add(value);
  if (Array.isArray(value)) {
    return value.slice(0, MAX_COLLECTION_ITEMS).map(item => sanitizeValue(item, seen, depth + 1));
  }

  return Object.fromEntries(
    Object.entries(value)
      .slice(0, MAX_COLLECTION_ITEMS)
      .map(([key, nestedValue]) => [
        key,
        SENSITIVE_FIELD_PATTERN.test(key) ? '[REDACTED]' : sanitizeValue(nestedValue, seen, depth + 1),
      ])
  );
}

/** Export the pure sanitizer for redaction, circular-reference, and depth-limit boundary tests. */
export function sanitizeLogContext(context: LogContext): LogContext {
  return sanitizeValue(context, new WeakSet<object>(), 0) as LogContext;
}

export interface ScopedLogger {
  debug(message: string, context?: LogContext): void;
  info(message: string, context?: LogContext): void;
  warn(message: string, context?: LogContext): void;
  error(message: string, context?: LogContext): void;
}

/**
 * Create a module logger. Callers should record only state and lengths needed for diagnosis, never transcription text
 * or audio content.
 */
export function createLogger(scope: string): ScopedLogger {
  const write = (
    level: keyof Pick<Console, 'debug' | 'info' | 'warn' | 'error'>,
    message: string,
    context?: LogContext
  ) => {
    const prefix = `[${scope}] ${message}`;
    if (context) {
      console[level](prefix, sanitizeLogContext(context));
    } else {
      console[level](prefix);
    }
  };

  return {
    debug: (message, context) => write('debug', message, context),
    info: (message, context) => write('info', message, context),
    warn: (message, context) => write('warn', message, context),
    error: (message, context) => write('error', message, context),
  };
}
