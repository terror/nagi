import { BASE, REPOSITORY } from '../lib/site';

export function Nav({ current }: { current?: 'changelog' }) {
  return (
    <nav className='bg-ground/85 sticky top-0 z-20 backdrop-blur-md'>
      <div className='mx-auto flex h-14 max-w-[928px] items-center justify-between gap-4 px-6'>
        <a href={`${BASE}#top`} className='text-[17px] font-[650]'>
          nagi
        </a>
        <div className='text-muted flex items-center gap-4 text-[14.5px] sm:gap-6'>
          <a href={`${BASE}#keys`} className='hover:text-ink transition-colors'>
            Keys
          </a>
          <a href={`${BASE}#get`} className='hover:text-ink transition-colors'>
            Get it
          </a>
          <a
            href={`${BASE}changelog/`}
            aria-current={current === 'changelog' ? 'page' : undefined}
            className='hover:text-ink aria-[current]:text-ink transition-colors'
          >
            Changelog
          </a>
          <a href={REPOSITORY} className='hover:text-ink transition-colors'>
            GitHub{' '}
            <span aria-hidden='true' className='hidden sm:inline'>
              ↗
            </span>
          </a>
        </div>
      </div>
    </nav>
  );
}
