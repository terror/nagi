import { useEffect, useState } from 'react';

import { BASE } from '../lib/site';

const LIGHTS = ['#ff5f57', '#febc2e', '#28c840'];

function Still({ name, shown }: { name: string; shown: boolean }) {
  return (
    <picture>
      <source
        media='(prefers-color-scheme: dark)'
        srcSet={`${BASE}media/${name}-dark.png`}
      />
      <img
        alt=''
        className={`absolute inset-0 h-full w-full transition-opacity duration-200 ${shown ? 'opacity-100' : 'opacity-0'}`}
        height={1680}
        src={`${BASE}media/${name}-light.png`}
        width={1760}
      />
    </picture>
  );
}

export function Window() {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const down = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key === 'p') {
        event.preventDefault();
        setOpen((open) => !open);
      } else if (event.key === 'Escape') {
        setOpen(false);
      }
    };

    window.addEventListener('keydown', down);
    return () => window.removeEventListener('keydown', down);
  }, []);

  return (
    <figure className='mx-auto max-w-[928px] px-6'>
      <div
        aria-label={
          open
            ? 'The nagi window with the note switcher open: a field to open or create a note above three recent notes'
            : 'The nagi window: a note of lightly styled Markdown on an empty page, with the caret on its last line'
        }
        className='border-rim relative aspect-[880/840] overflow-hidden rounded-[12px] border shadow-[0_28px_70px_-24px_rgb(0_0_0/0.45)]'
        role='img'
      >
        <Still name='writing' shown={!open} />
        <Still name='switcher' shown={open} />
        <div className='absolute top-[2.14%] left-[2.05%] flex w-[5.9%] justify-between'>
          {LIGHTS.map((light) => (
            <span
              key={light}
              className='aspect-square w-[23.1%] rounded-full'
              style={{ background: light }}
            />
          ))}
        </div>
      </div>
      <figcaption className='text-muted mt-5 flex items-center justify-center gap-3 text-[14.5px] leading-5'>
        <button
          aria-pressed={open}
          className='border-rim hover:bg-surface text-ink flex h-8 items-center rounded-[8px] border px-2.5 text-[14.5px] transition-colors'
          onClick={() => setOpen((open) => !open)}
          type='button'
        >
          ⌘P
        </button>
        {open ? 'closes the switcher again' : 'opens every note you have'}
      </figcaption>
    </figure>
  );
}
