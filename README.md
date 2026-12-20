# Tecnicom Browser 0.2.1 (experimental)

Navegador portable Windows x64 en Rust + Tao + Wry/WebView2.

## Cambios

- Barra de direcciones y búsqueda siempre visible.
- Pestañas con botón +, selección y cierre.
- Atrás, adelante, recarga e inicio.
- Favoritos con estrella, listado y eliminación.
- Guardado de favoritos en `Datos/favoritos.json` junto al ejecutable.
- Interfaz adaptable al tema claro/oscuro de Windows.

## Compilación sin instalar herramientas locales

Subir los archivos a la raíz del repositorio GitHub, incluyendo `.github/workflows/windows.yml`. GitHub Actions compila y adjunta el ZIP portable en Artifacts. Para un prerelease, crear la etiqueta `v0.2.1`.

## Limitaciones de esta versión

- No ha sido compilada ni ejecutada en Windows en este entorno: la compilación real se verificará en GitHub Actions.
- La barra refleja las URLs introducidas por el usuario; aún no se sincroniza con redirecciones ni navegación por enlaces internos de las páginas.
- Los títulos de pestañas son genéricos, no se extrae el título HTML.
- No hay aún gestor de descargas, bloqueo de publicidad ni modo privado.
- WebView2 Runtime debe estar disponible en Windows.
- Los datos portables deben ubicarse en una carpeta con permiso de escritura.

## Seguridad

El navegador bloquea la navegación manual a esquemas no HTTP(S). Las páginas web se procesan mediante el motor WebView2 del sistema. No se ha realizado auditoría de seguridad.

## Corrección 0.2.1

- Se usa `wry::Rect` y `EventLoopBuilder::<String>::with_user_event().build()` para Tao.
- El cierre de `run()` es compatible con el tipo de retorno Result.
- Las vistas de contenido y la barra se crean como vistas hijas para respetar sus dimensiones.
- La barra avisa cuando su documento está listo; el panel de favoritos amplía el área de la interfaz y no invade la vista de la web.
- La carpeta de datos de WebView2 se configura mediante su variable de entorno antes de iniciar el motor. Debe comprobarse en Windows con los datos reales.
- Se añaden pruebas unitarias a Actions antes de compilar y se muestran errores de escritura de favoritos.
- El favorito intenta obtener la URL actual de la vista. La sincronización continua de la dirección al navegar sigue pendiente.

## Actualización desde GitHub Manager

Extraer el contenido completo del ZIP fuente directamente en ENTRADA del perfil
`m4570r2/tecnicom-browser`, incluyendo la carpeta oculta `.github`.
Reemplazar los archivos anteriores y subir a main. Actions ejecutará las pruebas y la compilación.
Verificar que el registro indique tecnicom-browser v0.2.1. Descargar el ZIP portable de Artifacts.
No publicar una versión estable sin probar la interfaz, pestañas y persistencia de favoritos en Windows.

No hay herramientas Rust ni entorno Windows disponibles en este entorno de preparación;
la validación de Rust y de la ejecución sigue a cargo de Actions y del equipo Windows.
