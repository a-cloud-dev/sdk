import { createContext, type ReactNode } from 'react'
import Reconciler from 'react-reconciler'
import { ConcurrentRoot, DefaultEventPriority, DiscreteEventPriority, NoEventPriority } from 'react-reconciler/constants.js'
import { describe, flush, sameShape, type Child, type Container, type Instance, type TextInstance } from './tree.ts'

let lastId = 0
let priority: number = NoEventPriority
const registry = new Map<number, Instance>()

function detach(list: Child[], child: Child): void {
  const at = list.indexOf(child)
  if (at >= 0) list.splice(at, 1)
}

function place(list: Child[], child: Child, before?: Child): void {
  detach(list, child)
  list.splice(before ? list.indexOf(before) : list.length, 0, child)
}

function touch(container: Container | null, parent: Instance | null): void {
  if (parent) container?.dirty.add(parent)
}

let active: Container | null = null

function adopt(parent: Instance, child: Child, before?: Child): void {
  child.parent = parent
  place(parent.children, child, before)
  touch(active, parent)
}

function forget(instance: Child): void {
  if (instance.id === null) return
  registry.delete(instance.id)
  instance.children.forEach(forget)
}

function abandon(parent: Instance, child: Child): void {
  detach(parent.children, child)
  forget(child)
  touch(active, parent)
}

const HostTransitionContext = createContext<null>(null)

const reconciler = Reconciler({
  supportsMutation: true,
  supportsPersistence: false,
  supportsHydration: false,
  isPrimaryRenderer: true,
  noTimeout: -1 as const,
  scheduleTimeout: setTimeout,
  cancelTimeout: clearTimeout,
  getRootHostContext: () => ({}),
  getChildHostContext: (context: object) => context,
  getPublicInstance: (instance: Child) => instance,
  prepareForCommit: () => null,
  resetAfterCommit: flush,
  preparePortalMount: () => undefined,
  createInstance: (type: string, props: object, container: Container): Instance => {
    active = container
    const instance: Instance = { id: ++lastId, type, props, ...describe(type, props), children: [], parent: null }
    registry.set(instance.id, instance)
    container.dirty.add(instance)
    return instance
  },
  createTextInstance: (text: string): TextInstance => ({ id: null, text, parent: null }),
  appendInitialChild: (parent: Instance, child: Child) => adopt(parent, child),
  finalizeInitialChildren: () => false,
  shouldSetTextContent: () => false,
  appendChild: (parent: Instance, child: Child) => adopt(parent, child),
  insertBefore: (parent: Instance, child: Child, before: Child) => adopt(parent, child, before),
  removeChild: abandon,
  appendChildToContainer: (container: Container, child: Child) => place(container.roots, child),
  insertInContainerBefore: (container: Container, child: Child, before: Child) => place(container.roots, child, before),
  removeChildFromContainer: (container: Container, child: Child) => {
    detach(container.roots, child)
    forget(child)
  },
  clearContainer: (container: Container) => {
    container.roots.splice(0).forEach(forget)
  },
  commitUpdate: (instance: Instance, _type: string, _before: object, props: object) => {
    const next = describe(instance.type, props)
    instance.props = props
    if (sameShape(instance, next)) return
    instance.wire = next.wire
    instance.events = next.events
    active?.dirty.add(instance)
  },
  commitTextUpdate: (instance: TextInstance, _before: string, text: string) => {
    instance.text = text
    touch(active, instance.parent)
  },
  resetTextContent: () => undefined,
  hideInstance: () => undefined,
  unhideInstance: () => undefined,
  hideTextInstance: () => undefined,
  unhideTextInstance: () => undefined,
  detachDeletedInstance: () => undefined,
  getInstanceFromNode: () => null,
  beforeActiveInstanceBlur: () => undefined,
  afterActiveInstanceBlur: () => undefined,
  prepareScopeUpdate: () => undefined,
  getInstanceFromScope: () => null,
  setCurrentUpdatePriority: (next: number) => {
    priority = next
  },
  getCurrentUpdatePriority: () => priority,
  resolveUpdatePriority: () => (priority === NoEventPriority ? DefaultEventPriority : priority),
  shouldAttemptEagerTransition: () => false,
  trackSchedulerEvent: () => undefined,
  resolveEventType: () => null,
  resolveEventTimeStamp: () => -1.1,
  requestPostPaintCallback: () => undefined,
  maySuspendCommit: () => false,
  maySuspendCommitOnUpdate: () => false,
  maySuspendCommitInSyncRender: () => false,
  suspendOnActiveViewTransition: () => undefined,
  getSuspendedCommitReason: () => null,
  preloadInstance: () => true,
  startSuspendingCommit: () => undefined,
  suspendInstance: () => undefined,
  waitForCommitToBeReady: () => null,
  NotPendingTransition: null,
  HostTransitionContext,
  resetFormInstance: () => undefined,
  rendererVersion: '1.0.0',
  rendererPackageName: '@a-cloud/ui',
  extraDevToolsConfig: null,
  bindToConsole: () => () => undefined,
})

export const instanceOf = (id: number): Instance | undefined => registry.get(id)

export function createRoot(container: Container, onError: (failure: unknown) => void) {
  active = container
  const root = reconciler.createContainer(container, ConcurrentRoot, null, false, null, '', onError, onError, onError, () => undefined, null)
  return {
    render(element: ReactNode) {
      reconciler.updateContainerSync(element, root, null, null)
      reconciler.flushSyncWork()
    },
    dispatch(run: () => void) {
      const before = priority
      priority = DiscreteEventPriority
      try {
        run()
      } finally {
        priority = before
      }
      reconciler.flushSyncWork()
    },
  }
}
