// The generic object frame (ST-203 R-47, R-53..R-55, R-60, R-64): sticky header, Depth bar, scroll body, Inspect and agent slots. Skeleton (T-15).
import type { ReactNode } from 'react'
import type { Layer } from '../frame.ts'

export type FrameProps = {
  id: string
  title: string
  status: ReactNode
  actions: ReactNode
  fixture?: boolean
  layers: Record<Layer, ReactNode>
  inspect?: ReactNode
}
export function Frame(_p: FrameProps): ReactNode {
  return null
}
