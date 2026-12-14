<script lang="ts">
  import { onMount } from "svelte"
  import confetti from "canvas-confetti"
  import { X } from "lucide-svelte"

  let { onClose }: { onClose: () => void } = $props()

  let isClosing = $state(false)
  let primaryBtn: HTMLButtonElement | undefined = $state()

  $effect(() => {
    primaryBtn?.focus()
  })

  onMount(() => {
    const accent = getComputedStyle(document.documentElement)
      .getPropertyValue("--accent-primary").trim() || "#4572e3"
    const colors = [accent, "#6ea8fe", "#fbbf24", "#f472b6", "#34d399"]
    const base = { colors, zIndex: 100 }

    confetti({ ...base, particleCount: 140, spread: 100, startVelocity: 34, origin: { y: 0.35 } })

    const end = Date.now() + 1400
    let raf = 0
    const shower = () => {
      confetti({ ...base, particleCount: 2, angle: 60, spread: 55, origin: { x: 0, y: 0.2 } })
      confetti({ ...base, particleCount: 2, angle: 120, spread: 55, origin: { x: 1, y: 0.2 } })
      if (Date.now() < end) raf = requestAnimationFrame(shower)
    }
    shower()

    return () => {
      cancelAnimationFrame(raf)
      confetti.reset()
    }
  })

  function handleClose() {
    if (isClosing) return
    isClosing = true
    setTimeout(onClose, 150)
  }
</script>

<div
  class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-[60] p-4 modal-backdrop"
  class:closing={isClosing}
  role="presentation"
  onclick={(e) => { if (e.target === e.currentTarget) handleClose() }}
  onkeydown={(e) => { if (e.key === "Escape" || e.key === "Enter") handleClose() }}
>
  <div
    role="dialog"
    aria-modal="true"
    aria-labelledby="one-year-title"
    tabindex="-1"
    class="relative bg-[var(--content-bg)] rounded-lg border border-[var(--border-subtle)] shadow-md w-full max-w-md overflow-hidden modal-content"
    class:closing={isClosing}
  >
    <button
      onclick={handleClose}
      aria-label="Close"
      class="absolute top-3 right-3 p-1.5 rounded-sm text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-hover)] cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-primary)]/50"
    >
      <X size={18} />
    </button>

    <div class="flex flex-col items-center text-center px-8 pt-7 pb-7">
      <img src="/logo.png" alt="Octane" class="h-[96px] w-[96px] p-1" />

      <h2 id="one-year-title" class="mt-4 text-2xl font-semibold text-[var(--text-primary)] tracking-tight">
        One year of Octane
      </h2>

      <p class="mt-3 text-sm text-[var(--text-secondary)] leading-relaxed">
        It's been a year since i started building Octane and i'm really proud of where it is today.
        <span class="block mt-2">Thank you to everyone who's used it, reported bugs and shared ideas along the way. -karl</span>
      </p>

      <button
        bind:this={primaryBtn}
        onclick={handleClose}
        class="mt-6 h-7 px-6 rounded-md bg-[var(--accent-primary)] hover:bg-[var(--accent-hover)] text-white text-sm font-medium cursor-pointer focus:outline-none ring-2 ring-[var(--accent-hover)] ring-offset-2 ring-offset-[var(--content-bg)]"
      >
        Close
      </button>
    </div>
  </div>
</div>