export type Document = { id: number; title: string; file: string; name: string }
export type NewDocument = { title: string; file: string; name: string }
export type Details = { document: Document }
export type Documents = { documents: Array<Document> }

export type GetPath = '/' | `/${string}`
export type PostPath = '/'
export type DeletePath = `/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const remove = (path: DeletePath): DeletePath => path
