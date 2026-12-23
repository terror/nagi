import { Mark } from './mark';
import { Section } from './section';

const THINGS = [
  [
    'The page is the whole interface.',
    'No sidebar and no toolbar. nagi opens on the note you wrote in last, with the caret at its end, and the writing line stays a little above the bottom of the window.',
  ],
  [
    'The switcher is the whole library.',
    '⌘K lists what you wrote most recently, and every command. Type a few letters to find any note, or keep typing a name that does not exist yet and press Enter to start it.',
  ],
  [
    'A folder is the whole database.',
    'Every note is a Markdown file in a directory you choose. Edits are saved as you go, each one written beside the note and renamed over it, so a file is never left half written. Change a note in another editor and the page follows within a couple of seconds; change it while the page has edits of its own and both versions are kept.',
  ],
];

export function Things() {
  return (
    <Section id='things' title='Three things'>
      <div className='flex flex-col gap-[29px]'>
        {THINGS.map(([lead, body]) => (
          <p key={lead}>
            <Mark>**</Mark>
            <strong className='font-[650]'>{lead}</strong>
            <Mark>**</Mark> {body}
          </p>
        ))}
        <p className='text-muted'>
          <Mark>&gt; </Mark>Markdown stays as you typed it. Headings, emphasis,
          links and code are styled in place, and the marks only fade.
        </p>
      </div>
    </Section>
  );
}
