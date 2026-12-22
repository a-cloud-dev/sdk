export type Note = { id: number; title: string; done: boolean }
export type NewNote = { title: string; done?: boolean }
export type Notes = { notes: Array<Note> }

export type GetPath = '/'
export type PostPath = '/' | `/${string}/done`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
