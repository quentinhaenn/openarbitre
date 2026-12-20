// The scenarios place (ST-203 R-51..R-59): the fixture list, its four layers and the Fixture controls. Deleted with the fixture when C.3 lands. Skeleton (T-15).
import type { ReactNode } from 'react'
import { FIXTURE } from '../frameFixture.ts'
import { Frame } from './Frame.tsx'

export function Scenarios(): ReactNode {
  void FIXTURE
  void Frame
  return null
}
