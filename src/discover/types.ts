export type DiscoverMode = 'grid' | 'list';
export type CatalogSort = 'title' | 'updated';
export type CatalogGame = {
  id: string; providerId: string; sourceGameId: string; title: string; summary: string; developer: string;
  genres: string[]; platforms: string[]; coverTone: string; updatedAt: string; officialUrl: string; isFree: boolean | null;
  coverUrl?: string | null; priceLabel?: string | null; discountPercent?: number | null; currency?: string | null; purchaseUrl?: string | null;
};
export type ProviderCapabilities = { search: boolean; categories: boolean; details: boolean; downloadOffers: boolean };
export interface CatalogProvider { readonly id: string; readonly name: string; readonly capabilities: ProviderCapabilities; search(query: string): Promise<CatalogGame[]>; }
