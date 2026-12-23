import { Section } from './section';

const NUMBERS = [
  ['0.13 ms', 'a keystroke to its frame, in a 10 KiB note'],
  ['1.5 ms', 'the same keystroke, in a 1 MiB note'],
  ['10 ms', 'to style 1 MiB of Markdown from nothing'],
];

export function Speed() {
  return (
    <Section id='speed' title='Fast enough to forget'>
      <p>
        A keystroke costs the same whatever the size of the note. Styling is
        done a line at a time, only the lines an edit touches are read again,
        and files are read and written off the thread that draws.
      </p>
      <dl className='mt-[29px] grid gap-x-6 gap-y-5 sm:grid-cols-3'>
        {NUMBERS.map(([number, what]) => (
          <div key={number} className='flex flex-col-reverse'>
            <dt className='text-muted text-[14.5px] leading-5'>{what}</dt>
            <dd className='text-[27px] leading-9 font-[650]'>{number}</dd>
          </div>
        ))}
      </dl>
      <p className='text-muted mt-[29px] text-[14.5px] leading-[22px]'>
        Measured in a release build with the real key handler, view, layout and
        paint recording, without presenting to the screen.
      </p>
    </Section>
  );
}
