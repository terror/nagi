import { BASE, REPOSITORY } from '../lib/site';

export function Nav() {
  return (
    <nav className='bg-ground/85 sticky top-0 z-20 backdrop-blur-md'>
      <div className='mx-auto flex h-14 max-w-[928px] items-center justify-between px-6'>
        <a href={`${BASE}#top`} className='text-[17px] font-[650]'>
          nagi
        </a>
        <div className='text-muted flex items-center gap-6 text-[14.5px]'>
          <a href='#keys' className='hover:text-ink transition-colors'>
            Keys
          </a>
          <a href='#get' className='hover:text-ink transition-colors'>
            Get it
          </a>
          <a href={REPOSITORY} className='hover:text-ink transition-colors'>
            GitHub <span aria-hidden='true'>↗</span>
          </a>
        </div>
      </div>
    </nav>
  );
}
