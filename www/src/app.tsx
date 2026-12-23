import { Footer } from './components/footer';
import { Get } from './components/get';
import { Hero } from './components/hero';
import { Keys } from './components/keys';
import { Nav } from './components/nav';
import { Speed } from './components/speed';
import { Things } from './components/things';
import { Window } from './components/window';

export function App() {
  return (
    <>
      <Nav />
      <main>
        <Hero />
        <Window />
        <Things />
        <Keys />
        <Speed />
        <Get />
      </main>
      <Footer />
    </>
  );
}
