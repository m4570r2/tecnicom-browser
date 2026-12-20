# Tecnicom Browser 0.3.1

Navegador experimental de escritorio para Windows x64, portable, escrito en Rust
(Tao 0.30.8 y Wry 0.47.2), con el motor Microsoft Edge WebView2 del sistema.
No requiere instalar Rust ni Visual Studio en el equipo de uso.

## Corrección 0.3.1

Se corrige E0609 al compilar con adblock 0.13.9. Su resultado de filtrado
no incluye el campo antiguo `matched`; se usa el método `should_block()`
en el interceptor y en las pruebas unitarias. Este método respeta las
excepciones y la prioridad de las reglas. Se mantiene la versión exacta
de la dependencia y todas las funciones y datos de 0.3.0.

Se agregan pruebas de excepciones, reglas importantes y lista de permitidos.
No se modifica el diseño ni se requiere borrar la carpeta Datos/.

## Configuración

Pulsa el engranaje ⚙ situado a la derecha de la barra.

- **Inicio:** dirección HTTP/HTTPS que se abre al iniciar el navegador y al pulsar
  el botón Inicio. Permite usarla también para pestañas nuevas; si no, se abre Google.
- **Marcadores:** crear, editar nombre y URL, eliminar. La estrella de la barra
  sigue permitiendo guardar o quitar la página actual.
- **Bloqueos:** activar o desactivar globalmente la protección; seleccionar publicidad
  (EasyList), rastreadores (EasyPrivacy), molestias (Fanboy's Annoyance List),
  ocultación CSS, ventanas emergentes y solicitudes de notificaciones.
  Añade dominios a bloquear o permitir, uno por línea (sin protocolo ni ruta).
  Una excepción incluye subdominios y permite solicitudes hacia ese dominio o desde
  la página principal de ese dominio. Las ventanas emergentes se evalúan según su
  destino; la denegación de notificaciones es independiente.
- Pulsa **Guardar configuración** para aplicar cambios. Se recargan las pestañas.
  Guarda los marcadores individualmente con **Guardar marcador**.
- El contador de protección en la barra se reinicia al cerrar la aplicación.
  En Configuración se muestran solicitudes inspeccionadas, bloqueos,
  errores del interceptor, total acumulado de vistas en que se instaló y líneas
  de cada lista incluida (EasyList / EasyPrivacy / Fanboy, no son el número de
  reglas efectivas). El botón Protección alterna la protección general y recarga la
  pestaña activa.

## Protección publicitaria

El interceptor nativo WebResourceRequested evalúa las peticiones HTTP(S) que
WebView2 entrega según las reglas del motor adblock-rust de Brave Software.
Si coincide una regla de bloqueo, devuelve una respuesta local vacía antes de
transferir el recurso. Se instala antes de cargar la página inicial de cada pestaña.
La protección visual usa selectores CSS de las listas y un pequeño conjunto de
selectores básicos; realiza una inspección periódica en la pestaña activa.

GitHub Actions descarga EasyList, EasyPrivacy y Fanboy's Annoyance List en la
compilación, comprueba que parezcan listas completas y registra sus hashes SHA-256.
El EXE contiene esas listas; también se conservan los originales en Listas/ dentro
del ZIP portable, junto con sus atribuciones. El fuente incluye únicamente
marcadores de posición, por lo que debe ejecutarse el script de descarga ANTES de
una compilación local. No es necesario descargar listas en el equipo donde se usa.
Las listas se actualizan mediante una nueva compilación. No se autoactualizan.

**No equivale a uBlock Origin ni a una implementación completa de Brave Shields.**
No ejecuta scriptlets, ni reglas procedimentales, ni implementa todos los
redireccionamientos de recursos. La interacción con iframes, trabajadores y
publicidad servida por el propio sitio depende de WebView2 y de las reglas.
Pueden quedar anuncios o superposiciones, y alguna regla puede romper una web.
No se ha realizado una auditoría de seguridad. No aceptes avisos engañosos de
Flash, reproducción, verificación de edad o notificaciones.

## Datos portables y actualización

A la primera ejecución se crea Datos/ junto al EXE en una carpeta escribible:
- Datos/configuracion.json: configuración persistente (al guardar).
- Datos/configuracion.json.bak: copia de configuración anterior cuando existe.
- Datos/favoritos.json: marcadores.
- Datos/WebView2: perfil asignado al motor (verificar creación en Windows).
- Datos/interfaz.log y Datos/error_inicio.txt: diagnóstico.
- Datos/bloqueo-dominios.txt: si se usaba en 0.2.2, se importa al cargar
  la configuración por primera vez.

Cierra el navegador, respalda Datos/ y sustituye el EXE por la versión nueva.
No borres Datos/ si quieres conservar marcadores y preferencias.

## Subir usando GitHub Manager

1. Selecciona el perfil m4570r2/tecnicom-browser.
2. Extrae el ZIP fuente directamente en ENTRADA del perfil (no dentro de otra
   carpeta), con Cargo.toml, src/, scripts/, tests/ y .github/ al mismo nivel.
3. Reemplaza los archivos existentes y sube a main, incluyendo la carpeta oculta
   .github y su workflow.
4. En GitHub > Actions > Tecnicom Browser - Windows portable, espera a que finalicen
   descarga de listas, pruebas y compilación.
5. Descarga Artifacts > Tecnicom-Browser-0.3.1-Windows-x64.
   Extrae hasta tener tecnicom-browser.exe y sus archivos.
6. Para generar un prerelease, crea y sube la etiqueta v0.3.1 solo después de
   comprobar Actions. El workflow publica el ZIP en Releases.

El equipo Windows necesita Microsoft Edge WebView2 Runtime disponible.
El ZIP no incluye una copia del runtime. El funcionamiento depende de su versión.

## Verificación manual en Windows

1. Abrir el portable, escribir una URL, crear y cerrar pestañas.
2. Abrir ⚙, configurar una página de inicio, guardar, cerrar y reabrir;
   comprobar el botón Inicio y el comportamiento de nuevas pestañas.
3. Crear un marcador, editar su nombre, comprobarlo al reiniciar y eliminarlo.
4. Comprobar que la protección esté activa y las tres listas tengan miles de
   líneas. Cargar una página que solicite un recurso conocido de publicidad.
   Comprobar que solicitudes inspeccionadas aumente y que bloqueos aumente cuando
   una regla coincida. Los errores deberían permanecer en cero.
5. Para comprobar el filtrado personalizado, añadir example.com, guardar y
   navegar a https://example.com/ (debe bloquearse); quitarlo y volver a probar.
6. Verificar bloqueo de ventanas emergentes y denegación de notificaciones.
7. Añadir una excepción en una página de confianza y verificar que se aplique.
8. Si aparecen anuncios, anotar URL, captura y los valores de diagnóstico para
   identificar si falla el interceptor o si es necesario ampliar las reglas.

## Estado de validación

La prueba JavaScript de la interfaz y el contrato de mensajes usa un DOM simulado.
El workflow ejecuta además pruebas Rust de URL, reglas de bloqueo y configuración,
y compila el binario real en Windows. En el entorno de preparación no hay Rust
ni Windows. La compilación y ejecución nativa de 0.3.1 todavía no se han validado.
La interfaz conserva la barra de direcciones, pestañas, botones de navegación,
favoritos y adaptación al tema del sistema. No hay gestor de descargas ni modo
privado todavía. Las implementaciones de vista y perfil requieren prueba real.
