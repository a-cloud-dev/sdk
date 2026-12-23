import { expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import type { WireNode } from '../src/protocol.ts'

const picker = (accept: string[]): WireNode[] => [[1, 'Page', { title: 'x' }, [], [2]], [2, 'FilePicker', { label: 'Folder', open: true, kind: 'folder', write: true, accept }, ['choose'], []]]
const apply = (accept: string[]) => applyCommit(emptyTree, { nodes: picker(accept), roots: [1] }, () => true, 'strict')

test('a picker asks for folders and media types', () => {
  expect(() => apply(['image/*', 'application/pdf'])).not.toThrow()
  expect(() => apply(['pdf'])).toThrow(Refused)
})
