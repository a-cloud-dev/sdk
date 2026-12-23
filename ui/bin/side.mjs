const LITERAL = /\snav=(?:"(strip|none)"|'(strip|none)'|\{\s*["'](strip|none)["']\s*\})/g

export function declaredSide(sources) {
  const found = new Set(sources.flatMap((source) => [...source.matchAll(LITERAL)].map((match) => match[1] ?? match[2] ?? match[3])))
  return found.size === 1 ? [...found][0] : undefined
}
