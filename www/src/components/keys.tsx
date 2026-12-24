import { Section } from './section';

const KEYS = [
  [
    '⌘K',
    'Open the menu: recent notes, every command, and the text of every note',
  ],
  ['↑ ↓', 'Move through what it found'],
  ['↩', 'Open the note, or create it when nothing matches'],
  ['⇧↩', 'Create the note even when something matches'],
  ['⌘N', 'Start a note, named by its first line'],
  ['⌘T', 'Open the note named for today’s date, or start it'],
  ['⌘F', 'Find in the note; ↩ and ⌘G step through the matches'],
  ['⌘D', 'Dim everything but the paragraph you are in'],
  ['⌘I', 'Show the word count beside the title'],
  ['⌘R', 'Rename the note, or move it with a folder in its name'],
  ['⌘,', 'Open the settings: notes folder, font, text size and appearance'],
  ['⌘⌫', 'In the switcher, twice: move the note to the trash'],
  ['esc', 'Go back to the page'],
];

export function Keys() {
  return (
    <Section id='keys' title='Keys'>
      <dl className='border-faint grid grid-cols-[auto_1fr] border-t'>
        {KEYS.map(([key, does]) => (
          <div
            key={key}
            className='border-faint col-span-2 grid grid-cols-subgrid items-center gap-x-6 border-b py-2.5'
          >
            <dt>
              <kbd className='bg-code rounded-[6px] px-2 py-1 font-sans text-[14.5px]'>
                {key}
              </kbd>
            </dt>
            <dd>{does}</dd>
          </div>
        ))}
      </dl>
      <p className='text-muted mt-[29px]'>
        There is no key for saving. Every edit is written half a second after
        the last keystroke, and at once when you switch notes, leave the window
        or quit.
      </p>
    </Section>
  );
}
