export type Change = { detail: string; title: string };

export type Release = {
  changes: Change[];
  date: string;
  summary: string;
  version: string;
};

export const RELEASES: Release[] = [
  {
    version: '0.1.0',
    date: '2026-12-23',
    summary:
      'The first release: one page to write on, one switcher for every note, and a folder of Markdown files underneath.',
    changes: [
      {
        title: 'One quiet page',
        detail:
          'nagi opens on the note you wrote in last, ready to type. There is no sidebar, no toolbar and nothing to set up.',
      },
      {
        title: 'Markdown, styled as you type',
        detail:
          'Headings, emphasis, links and code take their shape in place. The marks you typed stay where they are and only fade.',
      },
      {
        title: 'Every note, one shortcut away',
        detail:
          '⌘P lists what you wrote most recently. Type a few letters to find any note, or a new name to start one.',
      },
      {
        title: 'Saved without asking',
        detail:
          'Every edit is saved half a second after you stop typing, and at once when you switch notes, leave the window or quit.',
      },
      {
        title: 'Your notes are just files',
        detail:
          'Each note is a Markdown file in your notes folder. Change one in another app and the page follows within a couple of seconds.',
      },
      {
        title: 'Find in the note',
        detail:
          '⌘F finds text in the note you are in. Return and ⌘G step through the matches.',
      },
      {
        title: 'One paragraph at a time',
        detail: '⌘D dims everything but the paragraph you are writing.',
      },
      {
        title: 'Rename and move',
        detail:
          '⌘R renames the note you are in. Put a folder in the name to move it there.',
      },
      {
        title: 'Delete without losing',
        detail:
          '⌘⌫ in the switcher, pressed twice, moves a note into a trash folder inside your notes folder. Move the file back to restore it.',
      },
      {
        title: 'A word count when you ask',
        detail: '⌘I shows the count beside the title, and hides it again.',
      },
      {
        title: 'Light and dark',
        detail: 'nagi follows the appearance your system is set to.',
      },
      {
        title: 'Long notes stay quick',
        detail:
          'A keystroke in a note a megabyte long still reaches the screen in under two milliseconds.',
      },
    ],
  },
];
