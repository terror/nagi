import { RELEASES, type Release } from '../lib/releases';
import { REPOSITORY } from '../lib/site';
import { Mark } from './mark';

const DATE = new Intl.DateTimeFormat('en-US', {
  dateStyle: 'long',
  timeZone: 'UTC',
});

function Entry({ release }: { release: Release }) {
  return (
    <section id={release.version} className='scroll-mt-20 pt-20 sm:pt-28'>
      <h2 className='text-[22px] leading-[30px] font-[650]'>
        <Mark>## </Mark>
        <a
          href={`#${release.version}`}
          className='hover:text-accent transition-colors'
        >
          {release.version}
        </a>
      </h2>
      <p className='text-muted mt-1 text-[14.5px] leading-5'>
        <time dateTime={release.date}>
          {DATE.format(new Date(release.date))}
        </time>
        {' · '}
        <a
          href={`${REPOSITORY}/releases/tag/${release.version}`}
          className='hover:text-ink underline underline-offset-4 transition-colors'
        >
          Download
        </a>
      </p>
      <p className='mt-[29px]'>{release.summary}</p>
      <ul className='mt-[29px] flex flex-col gap-5'>
        {release.changes.map((change) => (
          <li key={change.title} className='grid grid-cols-[auto_1fr]'>
            <Mark>-&nbsp;</Mark>
            <div>
              <h3 className='font-[650]'>{change.title}</h3>
              <p className='text-muted'>{change.detail}</p>
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}

export function Timeline() {
  return (
    <div
      id='top'
      className='mx-auto max-w-[620px] px-6 pt-16 text-[17px] leading-[29px] sm:pt-28'
    >
      <header>
        <h1 className='text-[38px] leading-[1.12] font-[650] tracking-[-0.02em] sm:text-[54px]'>
          <Mark># </Mark>Changelog
        </h1>
        <p className='mt-[29px]'>What is new in nagi, release by release.</p>
      </header>
      {RELEASES.map((release) => (
        <Entry key={release.version} release={release} />
      ))}
    </div>
  );
}
