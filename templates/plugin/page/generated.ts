export type Note = { id: number; title: string; done: boolean }
export type NewNote = { title: string; done?: boolean }

export type GetPath = string
export type PostPath = string
export type PutPath = string
export type PatchPath = string
export type DeletePath = string

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const patch = (path: PatchPath): PatchPath => path
export const remove = (path: DeletePath): DeletePath => path
