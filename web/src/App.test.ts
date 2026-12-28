import { fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from './App.svelte'

beforeEach(() => {
  vi.setSystemTime(new Date(2028, 1, 29, 23, 30))
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

test('shows the current leap-year month and recorded dates', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue(new Response('["2028-02-01"]')),
  )
  render(App)

  expect(
    await screen.findByLabelText('2028-02-01: exercise recorded'),
  ).toBeTruthy()
  expect(screen.getByLabelText('2028-02-29: no exercise recorded')).toBeTruthy()
  expect(screen.queryByLabelText(/2028-02-30/)).toBeNull()
})

test('records and undoes today using the local date', async () => {
  const fetchMock = vi
    .fn()
    .mockResolvedValueOnce(new Response('[]'))
    .mockResolvedValue(new Response(null, { status: 204 }))
  vi.stubGlobal('fetch', fetchMock)
  render(App)

  const button = screen.getByRole('button', {
    name: 'I exercised today',
  }) as HTMLButtonElement
  await waitFor(() => expect(button.disabled).toBe(false))
  await fireEvent.click(button)
  await screen.findByText('Exercise recorded for today.')
  expect(fetchMock).toHaveBeenNthCalledWith(
    2,
    '/api/exercise/2028-02-29',
    expect.objectContaining({ method: 'PUT', body: '{"exercised":true}' }),
  )
  await fireEvent.click(
    screen.getByRole('button', { name: 'Undo today’s check-in' }),
  )
  await screen.findByText('No exercise recorded for today.')
  expect(fetchMock).toHaveBeenNthCalledWith(
    3,
    '/api/exercise/2028-02-29',
    expect.objectContaining({ method: 'PUT', body: '{"exercised":false}' }),
  )
})

test('allows reloading after a load failure', async () => {
  vi.stubGlobal(
    'fetch',
    vi
      .fn()
      .mockRejectedValueOnce(new Error('offline'))
      .mockResolvedValue(new Response('[]')),
  )
  render(App)

  expect(await screen.findByRole('alert')).toBeTruthy()
  expect(
    (
      screen.getByRole('button', {
        name: 'I exercised today',
      }) as HTMLButtonElement
    ).disabled,
  ).toBe(true)
  await fireEvent.click(
    screen.getByRole('button', { name: 'Reload check-ins' }),
  )
  await waitFor(() =>
    expect(
      (
        screen.getByRole('button', {
          name: 'I exercised today',
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(false),
  )
  expect(screen.queryByRole('alert')).toBeNull()
})

test('navigates to previous and next month', async () => {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('[]')))
  render(App)

  await waitFor(() =>
    expect(
      (
        screen.getByRole('button', {
          name: 'I exercised today',
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(false),
  )

  expect(screen.getByText('February 2028')).toBeTruthy()

  await fireEvent.click(screen.getByRole('button', { name: 'Previous month' }))
  await waitFor(() => expect(screen.getByText('January 2028')).toBeTruthy())
  expect(screen.queryByText('February 2028')).toBeNull()

  await fireEvent.click(screen.getByRole('button', { name: 'Next month' }))
  await waitFor(() => expect(screen.getByText('February 2028')).toBeTruthy())

  await fireEvent.click(screen.getByRole('button', { name: 'Next month' }))
  await waitFor(() => expect(screen.getByText('March 2028')).toBeTruthy())
})

test('shows recorded dates in a previous month', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue(new Response('["2028-01-15"]')),
  )
  render(App)

  await waitFor(() =>
    expect(
      (
        screen.getByRole('button', {
          name: 'I exercised today',
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(false),
  )

  await fireEvent.click(screen.getByRole('button', { name: 'Previous month' }))
  await waitFor(() => expect(screen.getByText('January 2028')).toBeTruthy())
  expect(
    await screen.findByLabelText('2028-01-15: exercise recorded'),
  ).toBeTruthy()
})

test('reports a save failure without marking today', async () => {
  vi.stubGlobal(
    'fetch',
    vi
      .fn()
      .mockResolvedValueOnce(new Response('[]'))
      .mockResolvedValue(new Response(null, { status: 500 })),
  )
  render(App)

  const button = screen.getByRole('button', {
    name: 'I exercised today',
  }) as HTMLButtonElement
  await waitFor(() => expect(button.disabled).toBe(false))
  await fireEvent.click(button)
  expect(await screen.findByRole('alert')).toBeTruthy()
  expect(screen.getByLabelText('2028-02-29: no exercise recorded')).toBeTruthy()
})
