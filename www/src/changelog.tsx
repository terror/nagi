import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { Footer } from './components/footer';
import { Nav } from './components/nav';
import { Timeline } from './components/timeline';
import './index.css';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Nav current='changelog' />
    <main>
      <Timeline />
    </main>
    <Footer />
  </StrictMode>
);
