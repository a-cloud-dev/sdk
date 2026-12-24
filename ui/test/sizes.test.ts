import { createElement, useState } from 'react'
import { readFileSync } from 'node:fs'
import { expect, test } from 'vitest'
import { Button, Page, RichText } from '../src/components.ts'
import type { Doc } from '../src/doc.ts'
import { useCall } from '../src/hooks.ts'
import { DOCUMENT_BYTES, MESSAGE_CHARS } from '../src/protocol.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

const long = (characters: number): Doc => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'x'.repeat(characters) }] }] })

function Text({ doc }: { doc: Doc }) {
  const call = useCall()
  const [answer, setAnswer] = useState('none')
  const save = () => void call('put', '/text', { doc }).then(({ errors }) => setAnswer(errors['call'] ?? 'saved'))
  return createElement(Page, { title: answer }, createElement(RichText, { label: 'Text', value: doc, readOnly: true }), createElement(Button, { onPress: save, children: 'Save' }))
}

definePlugin({ views: { Text } })

test.each([200_001, DOCUMENT_BYTES, 900_000])('a document of %i characters is shown', async (characters) => {
  const page = await openPage({ view: 'Text', data: { doc: long(characters) } })
  expect(JSON.stringify(page.find('RichText').props.value)).toHaveLength(JSON.stringify(long(characters)).length)
  page.close()
})

test('a call that is too large is answered and the page goes on', async () => {
  const page = await openPage({ view: 'Text', data: { doc: long(MESSAGE_CHARS) } })

  await page.press(page.find('Button', 'Save'))

  expect(page.find('Page').props.title).toBe('failed 413')
  expect(page.visits).toEqual([])
  page.close()
})

test('plugins and pages keep to one size of a document', () => {
  const plugin = readFileSync(new URL('../../crates/acloud/src/pages.rs', import.meta.url), 'utf8')
  const [, kib] = /DOCUMENT_BYTES: usize = (\d+) \* 1024;/.exec(plugin) ?? []
  expect(Number(kib) * 1024).toBe(DOCUMENT_BYTES)
})
