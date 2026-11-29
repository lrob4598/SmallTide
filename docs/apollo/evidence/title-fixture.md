# Title bypass: test helper versus deployment helper

**B3, tested:** SmallTide `0474f40`; archived Hermes checkout `a428f5344f777ccafe389c79d5b09384abef1437`. These excerpts show how the pressure harness constructed two disposable title profiles and checked the installed caller. They are not a safe editor for a general production YAML file. `cfg` is the known fixture profile and `h` is a new test directory.

```python
base,section=cfg.split('  title_generation:')
section=section.replace('      learn_routing: false','      temperature: 0\n      seed: 42\n      learn_routing: false'+('\n      cache_prompt: false' if bypass else ''))
(h/'config.yaml').write_text(base+'  title_generation:'+section)
```

CPU fixture: both calls used the real title builder; only the HTTP response was mocked. Assertions in `test_real_title_wire`:

```python
self.assertEqual(x['title'],'Prefix pressure test')
self.assertIs(x['wire'].get('cache_prompt','absent'),False) if bypass else self.assertNotIn('cache_prompt',x['wire'])
self.assertFalse(x['wire']['learn_routing'])
```

The original CPU suite passed five tests (default no-GPU mode, fixture provenance, pressure-state gate, title wire, serial orchestration). The wire test was rerun CPU-only for this reconciliation and passed. The [six hardware arms](title-B3.json) separately show actual titles in the side-call arms, the request-local boolean, and full follow-up time. Private URLs, raw wire bodies and prompt text are omitted. These fixtures do not verify the current production route.

**Research profile patch generator, prepared only:** the research proposal reports scope and repeat-application checks for `title_override.py`. Its original source/test bundle was not in the available return packet or located on Apollo. Those checks have not been independently reproduced; the B3 helpers above are not that generator. [Active-route validation remains open](https://github.com/lrob4598/SmallTide/issues/5).
