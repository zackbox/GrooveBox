/* Memory map of the STM32H753ZI chip. */
/* The linker uses this to decide where code and data are placed. */
MEMORY
{
  /* Flash memory: where the program is stored. 2 MB starting at this address. */
  FLASH : ORIGIN = 0x08000000, LENGTH = 2M
  /* RAM: working memory. We use the 128 KB fast block called DTCM. */
  RAM   : ORIGIN = 0x20000000, LENGTH = 128K
}