export interface UserInfo {
  id: string;
  admin_level: boolean;
  mail: string;
  name: string;
}

export interface UserSummary extends UserInfo {
  active: boolean;
  created_at: string;
}

export interface AdminService {
  name: string;
  label: string;
  auth_required: boolean;
  disabled: boolean;
  disabled_at: string | null;
  message: string | null;
  running_areas: number;
}

export interface AdminUserArea {
  id: string;
  name: string;
  active: boolean;
  services: string[];
  config: unknown;
  created_at: string;
  updated_at: string;
}

export interface AdminUserAreas {
  areas: AdminUserArea[];
  connections: { provider: string; expires_at: string }[];
}

export interface AdminAction {
  id: string;
  admin_id: string | null;
  admin_mail: string;
  target_id: string | null;
  target_mail: string | null;
  target_service: string | null;
  action: string;
  message: string | null;
  created_at: string;
}

export interface AuthResponse {
  access_token: string;
  user: UserInfo;
}

export interface WidgetInstance {
  uid: string;
  service: string;
  widgetId: string;
  params: Record<string, string | number>;
  refreshSecs: number;
  locked: boolean;
  x?: number;
  y?: number;
  w: number;
  h: number;
  minW: number;
  minH: number;
}

export interface ParamOption {
  value: string | number;
  label: string;
}

export interface ParamDefinition {
  name: string;
  type: 'string' | 'number' | 'integer';
  optional: boolean;
  enum?: ParamOption[];
  default?: unknown;
  minimum?: number;
  maximum?: number;
}

export interface WidgetDefinition {
  id: string;
  name: string;
  description: string;
  params: ParamDefinition[];
}

export interface ServiceDefinition {
  name: string;
  label: string;
  auth: 'none' | 'oauth2';
  widgets: WidgetDefinition[];
}

export interface WidgetEntry {
  service: string;
  id: string;
  w: number;
  h: number;
  minW: number;
  minH: number;
  defaultRefreshSecs: number;
}

export interface WeatherPlace {
  name: string;
  country: string | null;
  latitude: number;
  longitude: number;
}

export interface CurrentWeather {
  place: WeatherPlace;
  temperature: number;
  feels_like: number;
  wind_kmh: number;
  weather_code: number;
  units: 'celsius' | 'fahrenheit';
}

export interface ForecastDay {
  date: string;
  weather_code: number;
  temp_max: number;
  temp_min: number;
  precipitation_mm: number;
}

export interface DailyForecast {
  place: WeatherPlace;
  units: 'celsius' | 'fahrenheit';
  days: ForecastDay[];
}

export interface SoundCloudTrack {
  id: number | string;
  title: string;
  artist: string | null;
  duration_ms: number | null;
  artwork_url: string | null;
  permalink_url: string | null;
}

export interface SoundCloudPlaylistData {
  playlist: {
    id: number | string;
    title: string;
    artwork_url: string | null;
    permalink_url: string | null;
    embed_url: string;
  };
  tracks: SoundCloudTrack[];
}
