import { REPOSITORY } from '../lib/site';
import { Section } from './section';

export function Get() {
  return (
    <Section id='get' title='Get it'>
      <p>
        nagi runs on macOS and Linux. On macOS, the easiest way to install it is
        with{' '}
        <a
          href='https://brew.sh'
          className='hover:text-accent underline underline-offset-4 transition-colors'
        >
          Homebrew
        </a>
        :
      </p>
      <pre className='bg-code mt-[29px] overflow-x-auto rounded-[8px] px-4 py-3 font-mono text-[14.5px] leading-[26px]'>
        <code>brew install terror/tap/nagi</code>
      </pre>
      <p className='mt-[29px]'>
        Or download the app from{' '}
        <a
          href={`${REPOSITORY}/releases/latest`}
          className='hover:text-accent underline underline-offset-4 transition-colors'
        >
          the latest release
        </a>
        , or build it with a current Rust toolchain:
      </p>
      <pre className='bg-code mt-[29px] overflow-x-auto rounded-[8px] px-4 py-3 font-mono text-[14.5px] leading-[26px]'>
        <code>cargo install --locked --git {REPOSITORY}</code>
      </pre>
      <p className='mt-[29px]'>
        On macOS the app keeps itself up to date: it fetches a new release in
        the background and switches to it when you quit, or at once if you ask.
      </p>
      <p className='mt-[29px]'>
        Notes live in{' '}
        <code className='bg-code rounded-[4px] px-1 py-0.5 font-mono text-[15px]'>
          ~/Notes
        </code>
        . Choose another folder in the settings, a{' '}
        <kbd className='bg-code rounded-[6px] px-2 py-1 font-sans text-[14.5px]'>
          ⌘,
        </kbd>{' '}
        away.
      </p>
    </Section>
  );
}
