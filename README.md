# Tecnicom Browser 0.2.2 (experimental)

Navegador portable Windows x64 en Rust + Tao + Wry/WebView2.

## Cambios

- Barra de direcciones y búsqueda siempre visible.
- Pestañas con botón +, selección y cierre.
- Atrás, adelante, recarga e inicio.
- Favoritos con estrella, listado y eliminación.
- Guardado de favoritos en `Datos/favoritos.json` junto al ejecutable.
- Interfaz adaptable al tema claro/oscuro de Windows.

## Compilación sin instalar herramientas locales

Subir los archivos a la raíz del repositorio GitHub, incluyendo `.github/workflows/windows.yml`. GitHub Actions compila y adjunta el ZIP portable en Artifacts. Para un prerelease, crear la etiqueta `v0.2.2`.

## Limitaciones de esta versión

- No ha sido compilada ni ejecutada en Windows en este entorno: la compilación real se verificará en GitHub Actions.
- La dirección se actualiza por consulta periódica a la vista activa; pendiente de prueba en Windows.
- Los títulos de pestañas son genéricos, no se extrae el título HTML.
- No hay aún gestor de descargas ni modo privado. El bloqueador es inicial, basado en dominios y selectores CSS; no equivale a uBlock Origin.
- WebView2 Runtime debe estar disponible en Windows.
- Los datos portables deben ubicarse en una carpeta con permiso de escritura.

## Seguridad

El navegador bloquea la navegación manual a esquemas no HTTP(S). Las páginas web se procesan mediante el motor WebView2 del sistema. No se ha realizado auditoría de seguridad.

## Corrección anterior 0.2.1

- Se usa `wry::Rect` y `EventLoopBuilder::<String>::with_user_event().build()` para Tao.
- El cierre de `run()` es compatible con el tipo de retorno Result.
- Las vistas de contenido y la barra se crean como vistas hijas para respetar sus dimensiones.
- La barra avisa cuando su documento está listo; el panel de favoritos amplía el área de la interfaz y no invade la vista de la web.
- La carpeta de datos de WebView2 se configura mediante su variable de entorno antes de iniciar el motor. Debe comprobarse en Windows con los datos reales.
- Se añaden pruebas unitarias a Actions antes de compilar y se muestran errores de escritura de favoritos.
- El favorito intenta obtener la URL actual de la vista. La versión 0.2.2 añade sincronización periódica.

## Actualización desde GitHub Manager

Extraer el contenido completo del ZIP fuente directamente en ENTRADA del perfil
`m4570r2/tecnicom-browser`, incluyendo la carpeta oculta `.github`.
Reemplazar los archivos anteriores y subir a main. Actions ejecutará las pruebas y la compilación.
Verificar que el registro indique tecnicom-browser v0.2.2. Descargar el ZIP portable de Artifacts.
No publicar una versión estable sin probar la interfaz, pestañas y persistencia de favoritos en Windows.

No hay herramientas Rust ni entorno Windows disponibles en este entorno de preparación;
la validación de Rust y de la ejecución sigue a cargo de Actions y del equipo Windows.

## Versión 0.2.2: interfaz y protección

La barra se entrega desde un origen virtual de Wry: el HTML está incorporado en el EXE,
no depende de un sitio externo ni de un servidor local. Se valida el origen del canal IPC.
La app espera la confirmación de JavaScript y reintenta si no llega. Revisar
`Datos/interfaz.log` si la barra no aparece.

El bloqueo de red utiliza WebResourceRequested de WebView2 para responder localmente a
peticiones HTTP(S) de dominios publicitarios conocidos. Se instala antes de abrir el sitio.
Se agrega una lista inicial editable por contribuciones locales en
`Datos/bloqueo-dominios.txt` (un dominio adicional por línea; reiniciar).
La protección también cancela nuevas ventanas cuando está activa, deniega permisos de
notificaciones y aplica un filtro visual CSS limitado. El botón Protección muestra el
total de peticiones y nuevas ventanas bloqueadas y permite alternar el filtro; la denegación
de notificaciones se mantiene activa. El contador se reinicia cuando se cierra la app.
Las ventanas emergentes legítimas pueden quedar bloqueadas; no abrir avisos engañosos.

No implementa EasyList completo, reglas uBlock Origin, bloqueo universal, ni detección
garantizada de publicidad incrustada o por el propio sitio. Es una primera implementación.
El código usa las mismas versiones de Tao y Wry y WebView2 COM 0.33 con Windows 0.58
que la compilación anterior. La prueba del binario Windows es necesaria.

### Pruebas manuales (Windows)

1. Abrir el ZIP portable extraído en una carpeta escribible. La barra debe mostrar botones.
2. Escribir una URL, abrir/cerrar pestañas, guardar un favorito y confirmar su persistencia.
3. Con protección activa, cargar una página de prueba que solicite un recurso a
   doubleclick.net. Comprobar el incremento del contador y que el recurso no se descargue.
4. Verificar que ventanas emergentes no se abran con la protección activa, y que el
   permiso de notificaciones sea denegado.
5. Desactivar protección temporalmente en un sitio de confianza si rompe una función;
   reactivarla después. Comprobar que el botón refleja el estado.
