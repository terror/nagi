import type { ReactNode } from 'react';

export function Mark({ children }: { children: ReactNode }) {
  return (
    <span aria-hidden='true' className='text-marker font-normal'>
      {children}
    </span>
  );
}
