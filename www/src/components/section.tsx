import type { ReactNode } from 'react';

import { Mark } from './mark';

export function Section({
  children,
  id,
  title,
}: {
  children: ReactNode;
  id: string;
  title: string;
}) {
  return (
    <section
      id={id}
      className='mx-auto max-w-[620px] scroll-mt-20 px-6 pt-20 sm:pt-28'
    >
      <h2 className='text-[22px] leading-[30px] font-[650]'>
        <Mark>## </Mark>
        {title}
      </h2>
      <div className='mt-[29px] text-[17px] leading-[29px]'>{children}</div>
    </section>
  );
}
