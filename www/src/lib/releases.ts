export type Change = { detail: string; title: string };

export type Release = {
  changes: Change[];
  date: string;
  summary: string;
  version: string;
};

export const RELEASES: Release[] = [
  {
    version: '0.4.1',
    date: '2026-12-24',
    summary: 'Inline code sits quietly in the line.',
    changes: [
      {
        title: 'Plainer inline code',
        detail:
          'Words between backticks no longer have a box behind them, which used to cut through the backticks. The code font sets them apart on its own.',
      },
    ],
  },
  {
    version: '0.4.0',
    date: '2026-12-24',
    summary: 'A note for each day, one shortcut away.',
    changes: [
      {
        title: 'Today’s note',
        detail:
          '⌘T opens the note named for today’s date, and starts it if there isn’t one yet. It is in the ⌘K menu too.',
      },
    ],
  },
  {
    version: '0.3.1',
    date: '2026-12-24',
    summary: 'Your words are harder to lose, and the menu holds still.',
    changes: [
      {
        title: 'Nothing left behind',
        detail:
          'If a note cannot be saved, nagi stays on it the first time you switch or quit, and tells you why. It keeps trying, and saves the text as soon as it can.',
      },
      {
        title: 'Safe next to other apps',
        detail:
          'Text no longer goes missing when a note is changed, renamed or removed elsewhere while you are writing in it.',
      },
      {
        title: 'Tags and dates stay',
        detail:
          'Saving a note keeps its Finder tags and the date it was created.',
      },
      {
        title: 'A steadier menu',
        detail:
          'Your choice in the menu no longer moves as results arrive, and the menu fits inside a small window.',
      },
      {
        title: 'Escape clears an error',
        detail:
          'Press Escape to dismiss a message at the bottom of the window. Long messages wrap instead of running off the sides.',
      },
    ],
  },
  {
    version: '0.3.0',
    date: '2026-12-23',
    summary:
      'A plainer page, an icon of its own, and an app that keeps itself up to date.',
    changes: [
      {
        title: 'A plainer page',
        detail:
          'Code blocks no longer have colours or a box, and no longer close themselves. A note is lightly styled text and nothing more.',
      },
      {
        title: 'Up to date by itself',
        detail:
          'From this version on, the macOS app fetches new versions in the background. Press the button it offers, or quit, and the new one takes over.',
      },
      {
        title: 'An icon',
        detail:
          'A sleeping comma, the pause in a sentence. On macOS it follows the light, dark and clear looks of the Dock.',
      },
      {
        title: 'A shorter menu',
        detail:
          'The menu stops growing after eight entries and scrolls from there.',
      },
    ],
  },
  {
    version: '0.2.0',
    date: '2026-12-23',
    summary:
      'One menu for everything, search across every note, a settings page, and code blocks that look after themselves.',
    changes: [
      {
        title: 'One menu for everything',
        detail:
          '⌘K opens a single menu for recent notes, every command and the text of every note. Type to narrow it down.',
      },
      {
        title: 'Search every note',
        detail:
          'Type a few words in the menu and it finds them in any note, then opens the note at the match.',
      },
      {
        title: 'Settings',
        detail:
          '⌘, opens a page for the notes folder, the font, the text size and the appearance.',
      },
      {
        title: 'Code in quiet colour',
        detail:
          'A code block that names its language is coloured: keywords in bold, strings and numbers in one accent, comments and punctuation set back.',
      },
      {
        title: 'Code blocks close themselves',
        detail:
          'Type three backticks and the closing fence appears below. Return keeps the indentation, Tab indents, and ⌘↩ leaves the block.',
      },
      {
        title: 'Back where you left off',
        detail:
          'Switch to another note and back, and the caret and the page are where you left them.',
      },
      {
        title: 'Nothing lost to another editor',
        detail:
          'If a note changes on disk while you have unsaved edits, nagi keeps both: the file as it is, and your version beside it under a numbered name.',
      },
      {
        title: 'A typeface that travels with it',
        detail:
          'Atkinson Hyperlegible is built in, so the page looks the same on every machine.',
      },
      {
        title: 'Search in any script',
        detail:
          'Find and search ignore case beyond plain English letters, so É finds é.',
      },
      {
        title: 'The app from Homebrew',
        detail:
          'On macOS, Homebrew now installs the app itself, along with the nagi command that opens it.',
      },
    ],
  },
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
