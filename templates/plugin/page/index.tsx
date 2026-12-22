import { Button, definePlugin, Form, List, ListItem, Page, TextField, useForm, useT, useVisit } from '@a-cloud/ui'
import { post, type NewNote, type Note } from './generated.ts'

function Notes({ notes = [] }: { notes?: Note[] }) {
  const t = useT()
  const visit = useVisit()
  const form = useForm<Pick<NewNote, 'title'>>({ title: '' })
  return (
    <Page title={t('notes')}>
      <Form error={form.error} onSubmit={() => form.post(post('/'), { onSuccess: form.reset })}>
        <TextField label={t('title')} {...form.field('title')} />
        <Button type="submit" variant="filled" disabled={form.processing}>{t('add')}</Button>
      </Form>
      <List empty={t('empty')}>
        {notes.map((note) => (
          <ListItem
            key={note.id}
            title={note.title}
            struck={note.done}
            actions={[{ id: 'done', icon: 'check', label: t(note.done ? 'reopen' : 'tick'), pressed: note.done }]}
            onAction={() => void visit('post', post(`/${note.id}/done`))}
          />
        ))}
      </List>
    </Page>
  )
}

definePlugin({
  views: { Notes },
  messages: {
    en: { notes: 'Notes', title: 'Title', add: 'Add', empty: 'No notes yet', tick: 'Mark as done', reopen: 'Mark as open' },
    de: { notes: 'Notizen', title: 'Titel', add: 'Hinzufügen', empty: 'Noch keine Notizen', tick: 'Als erledigt markieren', reopen: 'Wieder öffnen' },
  },
})
