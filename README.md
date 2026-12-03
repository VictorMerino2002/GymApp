# Gym API

API REST de la aplicación Gym escrita en Rust con Axum. Se ejecuta en AWS Lambda detrás de API Gateway HTTP, persiste en DynamoDB y guarda los medios en S3 servidos por CloudFront.

## Stack

- Rust (edición 2024), Tokio, Axum 0.8, `lambda_http`
- AWS SDK: DynamoDB (`serde_dynamo`) y S3 (URLs prefirmadas)
- JWT (`jsonwebtoken`) y Argon2 para contraseñas
- Serverless Framework para la infraestructura

## Arquitectura

Arquitectura hexagonal:

```
src/
├── domain/
│   ├── entities/          User, Exercise, Session, Routine, ActiveRoutine,
│   │                      ExerciseHistory, Friendship, Activity, favoritos…
│   └── value_objects/     Role, Muscle, Equipment, ExerciseCategory,
│                          DifficultyLevel, Author, Page, Error, Jwt…
├── application/
│   ├── ports/             Repositorios, FileStorage, JwtEncoder,
│   │                      PasswordHasher, ApiListener
│   └── use_cases/         Un caso de uso por acción, agrupados por módulo
├── infrastructure/
│   ├── adapters/          DynamoDB, S3, Argon2, JWT, listeners Lambda/local
│   ├── bootstrap/         AppState: construye adaptadores desde variables de entorno
│   └── http/              Rutas, extractores (AuthUser, AdminUser, ApiJson,
│                          ApiQuery), CORS y respuestas
├── scripts/set_role.rs    Binario para cambiar el rol de un usuario
├── bin/seed-exercises/    Binario para cargar el catálogo
└── tests/                 Tests de casos de uso con repositorios en memoria
```

`main.rs` usa `LambdaApiListener` si existe `AWS_LAMBDA_FUNCTION_NAME` y `LocalApiListener` en `0.0.0.0:8080` en caso contrario.

## Endpoints

Públicos:

| Método | Ruta | Descripción |
| --- | --- | --- |
| POST | `/auth/register` | Registro |
| POST | `/auth/login` | Login |
| POST | `/auth/refresh` | Renovar tokens |

Protegidos (cabecera `Authorization: Bearer <access_token>`):

| Método | Ruta | Descripción |
| --- | --- | --- |
| POST | `/auth/logout` | Invalida los tokens del usuario |
| GET · PATCH · DELETE | `/me` | Perfil, actualizarlo, borrar la cuenta |
| POST | `/me/password` | Cambiar contraseña |
| GET · PUT · DELETE | `/me/active-routine` | Rutina activa: consultar, empezar, dejar |
| GET · POST | `/me/exercise-history` | Historial (`exercise_id`, `from`, `to`) y registrar serie |
| GET · DELETE | `/me/exercise-history/{id}` | Detalle y borrado de una serie |
| GET | `/me/favorite-routines` | Rutinas favoritas |
| GET | `/me/favorite-sessions` | Sesiones favoritas |
| GET | `/me/friends` | Amigos y solicitudes (`status`) |
| GET | `/me/feed` | Actividad de amigos |
| GET | `/me/leaderboard` | Clasificación entre amigos |
| GET · POST | `/exercises` | Catálogo (`name`, `muscle`, `category`, `equipment`) y alta (admin) |
| GET · PUT · DELETE | `/exercises/{id}` | Detalle, edición y borrado (admin) |
| GET · POST | `/sessions` | Listado (`author_id`, `muscle`) y alta |
| GET · PUT · DELETE | `/sessions/{id}` | Detalle, edición y borrado |
| POST | `/sessions/{id}/complete` | Completar sesión |
| POST · DELETE | `/sessions/{id}/favorite` | Marcar o desmarcar favorita |
| GET · POST | `/routines` | Listado (`author_id`) y alta |
| GET · PUT · DELETE | `/routines/{id}` | Detalle, edición y borrado |
| POST · DELETE | `/routines/{id}/favorite` | Marcar o desmarcar favorita |
| POST · DELETE | `/friends/{user_id}` | Enviar solicitud o eliminar amistad |
| POST | `/friends/{user_id}/accept` | Aceptar solicitud |
| GET | `/users` | Búsqueda por `username` |
| GET | `/users/{id}` | Perfil público |
| PUT | `/users/{id}/role` | Cambiar rol (admin) |
| POST | `/uploads` | Obtener URL prefirmada para subir un archivo |

Los listados se paginan con `limit` y `cursor` y devuelven `{ items, next_cursor }`.

Las sesiones y rutinas solo pueden editarlas su autor o un administrador.

## Autenticación

- Access token de 15 minutos y refresh token de 72 horas.
- Cada usuario tiene un `token_version`; logout y cambio de contraseña lo incrementan e invalidan los tokens anteriores.
- API Gateway limita `/auth/login` y `/auth/register` a 5 req/s (ráfaga 10) y el resto a 50 req/s (ráfaga 100).

## Gamificación

| Acción | XP |
| --- | --- |
| Serie registrada | 10 |
| Sesión completada | 50 |
| Récord personal | 25 |
| Racha semanal | 5 por semana, máximo 50 |
| Tope diario | 300 |

Los récords personales se guardan por ejercicio (más peso, o mismas kg con más repeticiones).

## Variables de entorno

| Variable | Descripción |
| --- | --- |
| `JWT_SECRET` | Secreto de firma (en AWS se lee de SSM `/gym-api/<stage>/jwt-secret`) |
| `USERS_TABLE`, `ACTIVITIES_TABLE`, `EXERCISES_TABLE`, `EXERCISE_HISTORY_TABLE`, `SESSIONS_TABLE`, `ROUTINES_TABLE`, `FAV_ROUTINES_TABLE`, `FAV_SESSIONS_TABLE`, `FRIENDSHIPS_TABLE` | Nombres de tablas DynamoDB (`gym-api-<stage>-<tabla>`) |
| `MEDIA_BUCKET` | Bucket S3 de medios |
| `MEDIA_BASE_URL` | URL de la distribución CloudFront de medios |

Las credenciales y la región de AWS se toman de la configuración estándar del SDK.

## Desarrollo local

La API local usa las tablas y el bucket reales del stage, así que necesita credenciales de AWS:

```bash
export AWS_REGION=eu-west-1
export JWT_SECRET=dev-secret
for t in users activities exercises exercise-history sessions routines fav-routines fav-sessions friendships; do
  var="$(echo "$t" | tr 'a-z-' 'A-Z_')_TABLE"
  export "$var=gym-api-dev-$t"
done
export MEDIA_BUCKET=<MediaBucketName>
export MEDIA_BASE_URL=<MediaBaseUrl>

cargo run --bin api
```

`MediaBucketName` y `MediaBaseUrl` son outputs del stack `gym-api-<stage>`.

Tests:

```bash
cargo test
```

## Despliegue

```bash
./deploy.sh [stage] [region]
```

Por defecto `dev` y `eu-west-1`. El script comprueba las credenciales y el secreto en SSM, compila con `cargo lambda build --release` y ejecuta `serverless deploy`. Si existe `/usr/bin/zig` lo usa para la compilación cruzada.

Para añadir un origen permitido por CORS, edita `custom.cors.origins` en `serverless.yml`.

## Utilidades

### Cargar el catálogo

```bash
cargo run --release --bin seed-exercises -- ../catalogue \
  --bucket <MediaBucketName> --media-base-url <MediaBaseUrl> \
  [--stage dev] [--region eu-west-1] [--skip-media] [--dry-run]
```

Lee `catalogue/exercises/*.json`, sube clips e imágenes a S3 y escribe los ejercicios en DynamoDB. `--dry-run` solo valida el catálogo sin llamar a AWS.

### Cambiar el rol de un usuario

```bash
cargo run --bin set-role -- <username> <admin|user> [stage] [region]
```
