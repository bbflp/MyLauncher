import type { CatalogGame, CatalogProvider } from './types';

// Local fixtures keep the Discover UI testable while network providers are being built.
// These entries are demonstrations, not live availability or download offers.
const fixtures: CatalogGame[] = [
  { id: 'openra', providerId: 'demo', sourceGameId: 'openra', title: 'OpenRA', summary: 'Стратегия в реальном времени на основе классических RTS-механик.', developer: 'OpenRA Team', genres: ['Стратегия'], platforms: ['Windows', 'Linux', 'macOS'], coverTone: 'coral', updatedAt: '2026-12-10', officialUrl: 'https://www.openra.net/', isFree: true },
  { id: '0ad', providerId: 'demo', sourceGameId: '0ad', title: '0 A.D.', summary: 'Историческая стратегия с масштабными сражениями и развитием цивилизации.', developer: 'Wildfire Games', genres: ['Стратегия'], platforms: ['Windows', 'Linux', 'macOS'], coverTone: 'sand', updatedAt: '2026-11-18', officialUrl: 'https://play0ad.com/', isFree: true },
  { id: 'supertuxkart', providerId: 'demo', sourceGameId: 'supertuxkart', title: 'SuperTuxKart', summary: 'Аркадные гонки с трассами, персонажами и локальным мультиплеером.', developer: 'SuperTuxKart Team', genres: ['Гонки', 'Аркада'], platforms: ['Windows', 'Linux', 'macOS'], coverTone: 'mint', updatedAt: '2026-10-29', officialUrl: 'https://supertuxkart.net/', isFree: true },
  { id: 'xonotic', providerId: 'demo', sourceGameId: 'xonotic', title: 'Xonotic', summary: 'Быстрый аренный шутер с открытым исходным кодом.', developer: 'Team Xonotic', genres: ['Шутер'], platforms: ['Windows', 'Linux', 'macOS'], coverTone: 'violet', updatedAt: '2026-09-22', officialUrl: 'https://xonotic.org/', isFree: true },
  { id: 'minetest', providerId: 'demo', sourceGameId: 'luanti', title: 'Luanti', summary: 'Открытая voxel-платформа с исследованием мира и пользовательскими режимами.', developer: 'Luanti Team', genres: ['Песочница'], platforms: ['Windows', 'Linux', 'macOS', 'Android'], coverTone: 'blue', updatedAt: '2026-12-02', officialUrl: 'https://www.luanti.org/', isFree: true },
  { id: 'hedgewars', providerId: 'demo', sourceGameId: 'hedgewars', title: 'Hedgewars', summary: 'Пошаговая тактическая игра с разрушаемыми аренами.', developer: 'Hedgewars Project', genres: ['Тактика', 'Аркада'], platforms: ['Windows', 'Linux', 'macOS'], coverTone: 'pink', updatedAt: '2026-08-14', officialUrl: 'https://www.hedgewars.org/', isFree: true },
  { id: 'mindustry', providerId: 'demo', sourceGameId: 'mindustry', title: 'Mindustry', summary: 'Строительство производственных цепочек и защита базы.', developer: 'Anuken', genres: ['Стратегия', 'Песочница'], platforms: ['Windows', 'Linux', 'macOS', 'Android'], coverTone: 'amber', updatedAt: '2026-11-05', officialUrl: 'https://mindustrygame.github.io/', isFree: true },
  { id: 'teeworlds', providerId: 'demo', sourceGameId: 'teeworlds', title: 'Teeworlds', summary: 'Многопользовательский платформенный экшен с динамичными матчами.', developer: 'Teeworlds Team', genres: ['Экшен', 'Платформер'], platforms: ['Windows', 'Linux', 'macOS'], coverTone: 'cyan', updatedAt: '2026-07-30', officialUrl: 'https://www.teeworlds.com/', isFree: true }
];

export const demoProvider: CatalogProvider = {
  id: 'demo',
  name: 'Демонстрационный каталог',
  capabilities: { search: true, categories: true, details: true, downloadOffers: false },
  async search(query: string) {
    const normalized = query.trim().toLocaleLowerCase();
    return fixtures.filter(game => !normalized || [game.title, game.summary, game.developer, ...game.genres].join(' ').toLocaleLowerCase().includes(normalized));
  }
};

export const demoGames = fixtures;
