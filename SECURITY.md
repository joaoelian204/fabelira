# Seguridad

## Avisar de un fallo

**No abras un issue público.** Usa [Report a vulnerability](../../security/advisories/new), en la pestaña Security: es privado. Cuenta qué se puede hacer, cómo repetirlo y en qué versión. Es un proyecto personal y no hay un plazo garantizado de respuesta.

Solo recibe arreglos la última versión publicada.

## Cómo se protege

- La sesión de Google vive en la cartera de contraseñas del sistema. A la máquina de Colab solo llegan direcciones de subida de un solo uso.
- Cada cambio pasa por análisis del código (CodeQL) y de las bibliotecas (cargo-deny y pip-audit), que se repiten cada lunes. También se miran las bibliotecas que se instalan en Colab.
- Las bibliotecas nuevas esperan entre 14 y 30 días antes de entrar. Los arreglos de seguridad no esperan.
- Las bibliotecas, los modelos y las automatizaciones están fijados a una versión exacta.
- El paquete se crea en GitHub desde el código público y queda firmado con su procedencia. Se puede comprobar:

  ```bash
  gh attestation verify ARCHIVO --repo DUEÑO/fabelira
  ```

- Al actualizar, la versión nueva solo se instala si su huella coincide con la publicada.
