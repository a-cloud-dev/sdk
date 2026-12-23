import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

const blocks = (key: string) => [{ key, label: 'Child pages', links: [{ title: 'Winter', to: '/pages/2' }] }]

test('a block has a plain key, and an older cloud says it cannot draw blocks', () => {
  const taken = ['children', 'include:42', 'a b'].map((key) => safeParse(contract.RichText.props, { label: 'Text', value: null, blocks: blocks(key) }).success)

  expect([taken, missing([[2, 'RichText', { blocks: blocks('children') }, [], []]], 41)]).toEqual([[true, true, false], 'RichText.blocks'])
})
