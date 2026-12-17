export function createAsyncCache<T>(ttl: number) {
  const values = new Map<string, { value: T; ts: number }>()
  const inflight = new Map<string, Promise<T>>()

  function peek(key: string): T | undefined {
    const entry = values.get(key)
    if (!entry) return undefined
    if (Date.now() - entry.ts > ttl) {
      values.delete(key)
      return undefined
    }
    return entry.value
  }

  function load(key: string, fetcher: () => Promise<T>): Promise<T> {
    const cached = peek(key)
    if (cached !== undefined) return Promise.resolve(cached)

    const pending = inflight.get(key)
    if (pending) return pending

    const request = fetcher()
      .then((value) => {
        values.set(key, { value, ts: Date.now() })
        return value
      })
      .finally(() => inflight.delete(key))

    inflight.set(key, request)
    return request
  }

  return { peek, load }
}

export function isFreshWithin(timestamp: number, ttl: number): boolean {
  return Date.now() - timestamp < ttl
}
