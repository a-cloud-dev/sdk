import { Button, definePlugin, FileField, FileLink, Form, List, ListItem, Page, TextField, useForm, useT, useVisit } from '@a-cloud/ui'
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
      <List label={t('documents')} empty={t('empty')}>
        {documents.map((document) => (
          <ListItem
            key={document.id}
            title={document.title}
            to={`/${document.id}`}
            actions={[{ id: 'remove', icon: 'trash', label: t('remove'), danger: true }]}
            onAction={() => void visit('delete', remove(`/${document.id}`))}
          />
        ))}
      </List>
    </Page>
  )
}

function Details({ document }: { document?: Document }) {
  const t = useT()
  if (!document) return null
  return (
    <Page title={document.title}>
      <FileLink label={t('download')} file={document.file} />
    </Page>
  )
}

definePlugin({
  views: { Documents, Details },
  messages: {
    en: { documents: 'Documents', title: 'Title', file: 'File', add: 'Add', remove: 'Remove', download: 'Download', empty: 'No documents yet' },
    de: { documents: 'Dokumente', title: 'Titel', file: 'Datei', add: 'Hinzufügen', remove: 'Entfernen', download: 'Herunterladen', empty: 'Noch keine Dokumente' },
  },
})
