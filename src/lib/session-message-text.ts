export const sessionMessageHeader =
  /^\[Codeg message from conversation (\d+)(?:; message ([\da-f-]{36})| \([^\r\n]*\) to you, conversation \d+ \([^\r\n]*\))?\]\r?\n\r?\n/
const automaticReplyHeader =
  /^\[Automatic reply from session (\d+)(?:; replying to ([\da-f-]{36}))?\]\r?\n\r?\n/
const legacyResultHeader =
  /^\[Result from conversation (\d+); turn [\da-f-]{36}; stop_reason [\w-]+\]\r?\n\r?\n/
const batchHeader =
  /^\[Codeg delegation results; count (\d+); messages ([\da-f-]{36}(?:, [\da-f-]{36})*)\]\r?\n\r?\n/
const batchItemHeader =
  /^\[Codeg message from conversation (\d+); message ([\da-f-]{36}); bytes (\d+)\]\r?\n\r?\n/

export type SessionMessageAnchor = {
  kind: "send" | "reply"
  messageId: string
}

export type SessionMessageSourceItem = {
  source: string
  text: string
}

/**
 * Split a merged delegation-results prompt (see `dispatch`'s batch path) back
 * into per-row entries. Item bodies are cut by the byte count in each item
 * header, not by the `---` separator, so a child's own text can carry a
 * separator line without mis-splitting. A malformed batch returns `null` and
 * the whole text renders as a plain message.
 */
export function parseSessionMessageBatch(text: string): {
  items: SessionMessageSourceItem[]
} | null {
  const envelope = text.match(batchHeader)
  if (!envelope) return null
  const count = Number(envelope[1])
  const ids = envelope[2]!.split(", ")
  if (!Number.isInteger(count) || count < 2 || ids.length !== count) return null
  const encoder = new TextEncoder()
  const bytes = encoder.encode(text.slice(envelope[0].length))
  const separator = encoder.encode("\n\n---\n\n")
  const items: SessionMessageSourceItem[] = []
  let offset = 0
  for (let index = 0; index < count; index++) {
    const rest = new TextDecoder().decode(bytes.subarray(offset))
    const header = rest.match(batchItemHeader)
    if (!header || header[2] !== ids[index]) return null
    const bodyStart = offset + encoder.encode(header[0]).length
    const bodyEnd = bodyStart + Number(header[3])
    const body = new TextDecoder().decode(bytes.subarray(bodyStart, bodyEnd))
    if (encoder.encode(body).length !== Number(header[3])) return null
    // Same display rule as the single-message path: the `[Result from …]`
    // header is protocol framing, so the item shows plain text.
    const result = body.match(legacyResultHeader)
    items.push({
      source: header[1]!,
      text: body
        .slice(result?.[0].length ?? 0)
        .replace(/^(?:[^\S\r\n]*\r?\n)+/, ""),
    })
    offset = bodyEnd
    if (index + 1 < count) {
      const next = bytes.subarray(offset, offset + separator.length)
      if (new TextDecoder().decode(next) !== "\n\n---\n\n") return null
      offset += separator.length
    }
  }
  if (offset !== bytes.length) return null
  return { items }
}

/** The message ids a merged batch carries, for jump-to-message matching. */
export function batchMessageIds(text: string): string[] {
  const envelope = text.match(batchHeader)
  return envelope ? envelope[2]!.split(", ") : []
}

export function parseSessionMessageText(text: string): {
  source: string
  text: string
  anchor?: SessionMessageAnchor
} | null {
  const source = text.match(sessionMessageHeader)
  const body = text.slice(source?.[0].length ?? 0)
  const reply = body.match(automaticReplyHeader)
  const result = body.match(legacyResultHeader)
  const match = source ?? reply ?? result
  if (!match) return null

  const messageId = (reply ?? match)[2]
  return {
    source: match[1]!,
    text: body
      .slice((reply ?? result)?.[0].length ?? 0)
      .replace(/^(?:[^\S\r\n]*\r?\n)+/, ""),
    ...(messageId && { anchor: { kind: reply ? "reply" : "send", messageId } }),
  }
}
