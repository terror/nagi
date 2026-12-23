import { REPOSITORY } from '../lib/site';
import { Mark } from './mark';

export function Hero() {
  return (
    <header
      id='top'
      className='mx-auto max-w-[620px] px-6 pt-16 pb-14 sm:pt-28 sm:pb-20'
    >
      <p className='text-muted text-[14.5px] leading-5'>
        <span lang='ja'>凪</span>, nagi: the lull between winds, when the sea
        goes flat and holds the sky.
      </p>
      <h1 className='mt-[29px] text-[38px] leading-[1.12] font-[650] tracking-[-0.02em] sm:text-[54px]'>
        <Mark># </Mark>A quiet place to write
        <span
          aria-hidden='true'
          className='bg-accent animate-caret ml-1 inline-block h-[0.95em] w-[3px] translate-y-[0.12em] rounded-[1px]'
        />
      </h1>
      <p className='mt-[29px] text-[17px] leading-[29px]'>
        nagi is a native note taking application. One page to write on, one
        switcher for every note, and a folder of Markdown files underneath.{' '}
        <Mark>**</Mark>
        <strong className='font-[650]'>Nothing else asks for attention.</strong>
        <Mark>**</Mark>
      </p>
      <div className='mt-[29px] flex flex-wrap gap-3 text-[14.5px]'>
        <a
          href='#get'
          className='bg-ink text-ground flex h-11 items-center rounded-[10px] px-5 font-[650] transition-opacity hover:opacity-90'
        >
          Get nagi
        </a>
        <a
          href={REPOSITORY}
          className='border-rim hover:bg-surface flex h-11 items-center rounded-[10px] border px-5 transition-colors'
        >
          View source
        </a>
      </div>
    </header>
  );
}
