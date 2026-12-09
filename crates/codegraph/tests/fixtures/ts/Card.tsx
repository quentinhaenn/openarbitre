import { Props } from './props';
export const Card = (p: Props) => <div>{p.title}</div>;
const Row = (p: Props) => {
  return <li>{p.title}</li>;
};
export const total = (a: number) => a + 1;
export function Page() { return <main/>; }
