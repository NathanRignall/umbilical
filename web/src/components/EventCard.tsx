import { useState } from 'react'
import type { PortalEvent } from '../lib/portal'

/**
 * Copies text without the async clipboard API, which only exists on https pages
 * (the portal is plain http), so fall back to a hidden textarea and execCommand.
 */
async function copy(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text)
      return true
    }
  } catch {
    /* fall through */
  }
  const ta = document.createElement('textarea')
  ta.value = text
  ta.setAttribute('readonly', '')
  ta.style.position = 'fixed'
  ta.style.opacity = '0'
  document.body.appendChild(ta)
  ta.select()
  ta.setSelectionRange(0, text.length)
  let ok = false
  try {
    ok = document.execCommand('copy')
  } catch {
    ok = false
  }
  ta.remove()
  return ok
}

/**
 * The current event's links on the welcome page. Links are plain absolute <a href>s with no
 * target: in the iOS sign-in sheet that's the variant reported to hand off to Safari once the
 * device is online (target=_blank is reported not to). Neither iOS nor Android guarantee it,
 * so each link also has a copy button to paste into a real browser.
 */
export function EventCard({ event }: { event: PortalEvent }) {
  const [copied, setCopied] = useState<string | null>(null)
  if (event.links.length === 0) return null

  return (
    <section className="mx-auto mt-6 w-full max-w-sm rounded-2xl bg-rose-950/35 p-4 text-left backdrop-blur">
      <h3 className="text-sm font-semibold tracking-wide text-rose-100/80">
        {event.emoji} {event.name}
      </h3>
      <ul className="mt-3 space-y-2">
        {event.links.map((l) => (
          <li key={l.url} className="flex items-center gap-2">
            <a
              href={l.url}
              rel="noopener"
              className="min-w-0 flex-1 rounded-xl bg-rose-50 px-4 py-2.5 text-rose-950 hover:bg-white"
            >
              <span className="block truncate font-semibold">{l.label} →</span>
              {l.description && <span className="block truncate text-xs text-rose-900/70">{l.description}</span>}
            </a>
            <button
              type="button"
              onClick={async () => {
                if (await copy(l.url)) {
                  setCopied(l.url)
                  setTimeout(() => setCopied((c) => (c === l.url ? null : c)), 2000)
                }
              }}
              className="w-[5.5rem] shrink-0 rounded-xl py-2.5 text-center text-xs font-medium text-rose-100/80 ring-1 ring-rose-50/25 hover:bg-rose-50/10"
            >
              {copied === l.url ? 'copied ✓' : 'copy link'}
            </button>
          </li>
        ))}
      </ul>
      <p className="mt-3 text-xs text-rose-100/60">
        If it opens in this little window, copy the link into Safari or Chrome instead.
      </p>
    </section>
  )
}
