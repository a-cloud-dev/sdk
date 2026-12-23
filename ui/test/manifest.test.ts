import * as v from 'valibot'
import { describe, expect, test } from 'vitest'
import { pageManifest } from '../src/manifest.ts'

const manifest = { name: 'Sample', icon: 'note', nav: [{ label: 'All', icon: 'list', path: '/' }] }

describe('pageManifest', () => {
  test('accepts name, icon and navigation', () => {
    expect(v.is(pageManifest, manifest)).toBe(true)
  })

  test('takes names in two languages, English required', () => {
    const named = (name: unknown) => v.is(pageManifest, { ...manifest, name, nav: [{ label: name, icon: 'list', path: '/' }] })

    expect([{ en: 'Work', de: 'Arbeit' }, { en: 'Work' }, { de: 'Arbeit' }, { en: 'Work', fr: 'Travail' }, { en: '' }].map(named)).toEqual([true, true, false, false, false])
  })

  test.each([
    ['an unknown icon', { ...manifest, icon: 'rocket' }],
    ['an unknown key', { ...manifest, className: 'x' }],
    ['a path that is not inside the plugin', { ...manifest, nav: [{ label: 'x', icon: 'list', path: 'https://example.test/' }] }],
    ['an empty name', { ...manifest, name: '' }],
  ])('refuses %s', (_, wrong) => {
    expect(v.is(pageManifest, wrong)).toBe(false)
  })
})
