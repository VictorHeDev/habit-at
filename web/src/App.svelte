<script lang="ts">
  import { onMount } from 'svelte'

  let today = $state(new Date())
  let viewDate = $state(new Date())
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
  const viewMonthLabel = $derived(
    viewDate.toLocaleDateString(undefined, { month: 'long', year: 'numeric' }),
  )
  const viewFirstWeekday = $derived(
    new Date(viewDate.getFullYear(), viewDate.getMonth(), 1).getDay(),
  )
  const viewDaysInMonth = $derived(
    new Date(viewDate.getFullYear(), viewDate.getMonth() + 1, 0).getDate(),
  )
  const calendarDays = $derived(
    Array.from({ length: viewDaysInMonth }, (_, i) => {
      const day = i + 1
      const date = dateKey(
        new Date(viewDate.getFullYear(), viewDate.getMonth(), day),
      )
      return { day, date, recorded: days.includes(date) }
    }),
  )

  async function loadDays(): Promise<void> {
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

  function previousMonth(): void {
    viewDate = new Date(viewDate.getFullYear(), viewDate.getMonth() - 1, 1)
  }

  function nextMonth(): void {
    viewDate = new Date(viewDate.getFullYear(), viewDate.getMonth() + 1, 1)
  }

  async function toggleToday(): Promise<void> {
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

  onMount((): (() => void) => {
    void loadDays()
    const refreshDate = (): void => {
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
    <div class="month-header">
      <button
        onclick={previousMonth}
        class="nav-button"
        aria-label="Previous month"
      >
        ‹
      </button>
      <h2 id="month-heading">{viewMonthLabel}</h2>
      <button onclick={nextMonth} class="nav-button" aria-label="Next month">
        ›
      </button>
    </div>
    <div class="calendar">
      {#each ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'] as weekday (weekday)}
        <span class="weekday">{weekday}</span>
      {/each}
      {#each Array.from({ length: viewFirstWeekday }, (_, i) => i) as blank (blank)}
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
