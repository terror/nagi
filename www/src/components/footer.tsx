import { REPOSITORY } from '../lib/site';

export function Footer() {
  return (
    <footer className='text-muted mx-auto flex max-w-[620px] flex-wrap justify-between gap-x-6 gap-y-2 px-6 pt-24 pb-16 text-[14.5px] leading-5 sm:pt-32'>
      <span>nagi is in the public domain.</span>
      <a href={REPOSITORY} className='hover:text-ink transition-colors'>
        github.com/terror/nagi
      </a>
    </footer>
  );
}
