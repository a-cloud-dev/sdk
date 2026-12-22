import { Button, definePlugin, Empty, FileField, FileLink, Form, IconButton, Page, Row, Stack, TextField, useForm, useT, useVisit } from '@a-cloud/ui'
import { post, remove, type Document, type NewDocument } from './generated.ts'

function Documents({ documents = [] }: { documents?: Document[] }) {
  const t = useT()
  const visit = useVisit()
  const form = useForm<Pick<NewDocument, 'title'>>({ title: '' })
  return (
    <Page title={t('documents')}>
      <Form error={form.error} onSubmit={() => form.post(post('/'), { onSuccess: form.reset })}>
        <TextField label={t('title')} {...form.field('title')} />
        <FileField label={t('file')} {...form.files} />
        <Button type="submit" variant="filled" disabled={form.processing}>{t('add')}</Button>
      </Form>
      {documents.length === 0 ? <Empty title={t('empty')} icon="folder" /> : null}
      <Stack gap={1}>
        {documents.map((document) => (
          <Row key={document.id} gap={2} wrap={false}>
            <FileLink label={document.title} file={document.file} />
            <IconButton icon="trash" label={`${t('remove')}: ${document.title}`} onPress={() => void visit('delete', remove(`/${document.id}`))} />
          </Row>
        ))}
      </Stack>
    </Page>
  )
}

definePlugin({
  views: { Documents },
  messages: {
    en: { documents: 'Documents', title: 'Title', file: 'File', add: 'Add', remove: 'Remove', empty: 'No documents yet' },
    de: { documents: 'Dokumente', title: 'Titel', file: 'Datei', add: 'Hinzufügen', remove: 'Entfernen', empty: 'Noch keine Dokumente' },
  },
})
