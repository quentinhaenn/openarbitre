import { Block as B } from './block';
import * as util from './util';
export interface Item { id: number }
type Id = string
export function reconcile(a: B): number { return util.norm(a.id) }
export const LIMIT = 3;
