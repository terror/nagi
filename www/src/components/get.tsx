import { REPOSITORY } from '../lib/site';
import { Section } from './section';

export function Get() {
  return (
    <Section id='get' title='Get it'>
      <p>
        nagi is young and has no releases yet. It builds from source on macOS
        and Linux with a current Rust toolchain.
      </p>
      <pre className='bg-code mt-[29px] overflow-x-auto rounded-[8px] px-4 py-3 font-mono text-[14.5px] leading-[26px]'>
        <code>
          git clone {REPOSITORY}
          {'\n'}cd nagi
          {'\n'}cargo run --release
        </code>
      </pre>
      <p className='mt-[29px]'>
        Notes live in{' '}
        <code className='bg-code rounded-[4px] px-1 py-0.5 font-mono text-[15px]'>
          ~/Notes
        </code>
        . Pass{' '}
        <code className='bg-code rounded-[4px] px-1 py-0.5 font-mono text-[15px]'>
          --library
        </code>{' '}
        to write somewhere else.
      </p>
    </Section>
  );
}
