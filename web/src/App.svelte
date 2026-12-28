<script lang="ts">
  import { onMount } from 'svelte'

  let today = $state(new Date())
  let days = $state<string[]>([])
  let loading = $state(true)
  let loaded = $state(false)
  let saving = $state(false)
  let error = $state('')

  function dateKey(date: Date): string {
    const year = date.getFullYear()
    const month = String(date.getMonth() + 1).padStart(2, '0')
    const day = String(date.getDate()).padStart(2, '0')
    return `${year}-${month}-${day}`
  }

  const todayKey = $derived(dateKey(today))
  const exercisedToday = $derived(days.includes(todayKey))
  const monthLabel = $derived(
    today.toLocaleDateString(undefined, { month: 'long', year: 'numeric' }),
  )
  const firstWeekday = $derived(
    new Date(today.getFullYear(), today.getMonth(), 1).getDay(),
  )
  const daysInMonth = $derived(
    new Date(today.getFullYear(), today.getMonth() + 1, 0).getDate(),
  )
  const calendarDays = $derived(
    Array.from({ length: daysInMonth }, (_, i) => {
      const day = i + 1
      const date = dateKey(new Date(today.getFullYear(), today.getMonth(), day))
      return { day, date, recorded: days.includes(date) }
    }),
  )

  async function loadDays() {
    loading = true
    error = ''
    try {
      const response = await fetch('/api/exercise')
      if (!response.ok) throw new Error()
      days = await response.json()
      loaded = true
    } catch {
      loaded = false
      error = 'Could not load exercise check-ins. Please try again.'
    } finally {
      loading = false
    }
  }

  async function toggleToday() {
    const date = dateKey(new Date())
    const exercised = !days.includes(date)
    today = new Date()
    saving = true
    error = ''
    try {
      const response = await fetch(`/api/exercise/${date}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ exercised }),
      })
      if (!response.ok) throw new Error()
      days = exercised ? [...days, date] : days.filter((day) => day !== date)
    } catch {
      error = 'Could not save your check-in. Please try again.'
    } finally {
      saving = false
    }
  }

  onMount(() => {
    void loadDays()
    const refreshDate = () => {
      today = new Date()
    }
    const interval = setInterval(refreshDate, 60_000)
    window.addEventListener('focus', refreshDate)
    return () => {
      clearInterval(interval)
      window.removeEventListener('focus', refreshDate)
    }
  })
</script>

<main>
  <header>
    <h1>Habit-at</h1>
    <p>Exercise</p>
  </header>

  <section aria-labelledby="month-heading">
    <h2 id="month-heading">{monthLabel}</h2>
    <div class="calendar">
      {#each ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'] as weekday (weekday)}
        <span class="weekday">{weekday}</span>
      {/each}
      {#each Array.from({ length: firstWeekday }, (_, i) => i) as blank (blank)}
        <span aria-hidden="true"></span>
      {/each}
      {#each calendarDays as { day, date, recorded } (date)}
        <span
          class={{ day: true, recorded, today: date === todayKey }}
          aria-label="{date}: {recorded
            ? 'exercise recorded'
            : 'no exercise recorded'}"
        >
          {day}
        </span>
      {/each}
    </div>
    <p class="legend"><span class="legend-mark"></span> Exercise recorded</p>
  </section>

  <button onclick={toggleToday} disabled={loading || saving || !loaded}>
    {saving
      ? 'Saving…'
      : exercisedToday
        ? 'Undo today’s check-in'
        : 'I exercised today'}
  </button>
  {#if error}
    <p class="error" role="alert">{error}</p>
    {#if !saving}
      <button class="retry" onclick={loadDays}>Reload check-ins</button>
    {/if}
  {:else if loading}
    <p role="status">Loading check-ins…</p>
  {:else}
    <p role="status">
      {exercisedToday
        ? 'Exercise recorded for today.'
        : 'No exercise recorded for today.'}
    </p>
  {/if}
</main>
