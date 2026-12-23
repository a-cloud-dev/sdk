import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'

test('every event can be heard: a page names them in lower case', () => {
  const named = Object.values(contract).flatMap((component) => Object.keys(component.events))

  expect(named.filter((name) => name !== name.toLowerCase())).toEqual([])
})
