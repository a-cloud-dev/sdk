import { describe, expect, test } from 'vitest'
import { safeParse } from 'valibot'
import { declaredSide } from '../bin/side.mjs'
import { pageManifest } from '../src/manifest.ts'

describe('the side bar a page writes out', () => {
  test('a literal on a page is known before the page runs', () => {
    expect(declaredSide(['<Page title="Chat" onClose={() => go()} nav="strip">'])).toBe('strip')
    expect(declaredSide(["<Page\n  title={t('chat')}\n  nav={'none'}\n>", '<Page title="a" nav="none" />'])).toBe('none')
  })

  test('nothing is claimed where the pages disagree or compute it', () => {
    expect(declaredSide(['<Page nav="strip">', '<Page nav="none">'])).toBeUndefined()
    expect(declaredSide(['<Page nav={wide ? "strip" : undefined}>', '<nav="x">'])).toBeUndefined()
  })

  test('the package manifest carries it', () => {
    const page = { name: 'Chat', icon: 'people', nav: [] }
    expect(safeParse(pageManifest, { ...page, side: 'strip' }).success).toBe(true)
    expect(safeParse(pageManifest, { ...page, side: 'wide' }).success).toBe(false)
  })
})
